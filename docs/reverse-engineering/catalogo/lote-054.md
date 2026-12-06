# Catálogo — lote 054

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 7 · descartar 39 · indisponível 4 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [aimfeld/claude-plugins](https://github.com/aimfeld/claude-plugins) | garimpar | Há código real (script bash de auditoria de repositório, read-only) que serve como exemplo maduro de skill com script de coleta de estatísticas, mas é um único plugin de formato Claude Code, não biblioteca Rust reutilizável. |
| 2 | [alirezarezvani/claude-skills](https://github.com/alirezarezvani/claude-skills) | garimpar | Coleção maciça de skills em Markdown (a maior parte é conteúdo, não código), mas contém um mecanismo real e executável em Python (ciclo noturno de evolução de skills com portão de aceitação e staging) que pode inspirar o curador do 32.6. |
| 3 | [alpacalabsllc/skills-for-architects](https://github.com/alpacalabsllc/skills-for-architects) | garimpar | Não é Rust e o domínio é arquitetura/engenharia civil, mas tem código real e maduro de infraestrutura de skills e hooks de sessão (lint estrutural, auditoria de contexto, hook de bloqueio pós-escrita) com lições diretas para as fases 37.12/37.13 e 32.9 do zylos. |
| 4 | [anthropics/claude-plugins-official](https://github.com/anthropics/claude-plugins-official) | garimpar | Marketplace de plugins em markdown/TS, não Rust, mas os servidores MCP de canais (Telegram/Discord/iMessage) têm gate de acesso, pairing e aprovação por código que são código real e reaproveitável como referência para F15.8/F37.19; o resto é SKILL.md e docs. |
| 5 | [anthropics/code-migration-kit-with-claude-code](https://github.com/anthropics/code-migration-kit-with-claude-code) | garimpar | Kit real e determinístico de migração de código (depmap + fila + daemon de build), mas em Python/JS/bash e voltado a portagens de linguagem, não a Rust/agentes; vale extrair padrões, não o código. |
| 6 | [ashutoshsinghpr7/wikiskill](https://github.com/ashutoshsinghpr7/wikiskill) | garimpar | Framework Python real e testado de coevolução de skills com gating por validação, wiki persistente e comparação estatística — mecanismo reaproveitável que o plano não cobre integralmente. |
| 7 | [burntsushi/bstr](https://github.com/burntsushi/bstr) | garimpar | Biblioteca madura de byte strings (UTF-8 por convenção) com busca, Unicode e escape de bytes; útil só como dependência pontual, não como mecanismo novo ao plano. |
| 8 | [199-biotechnologies/claude-deep-research-skill](https://github.com/199-biotechnologies/claude-deep-research-skill) | descartar | Skill Python para pesquisa profunda do Claude Code, sem mecanismo reaproveitável que o plano já não cubra de forma melhor em Rust |
| 9 | [achilliesbot/achilles-ep-delphi-plugin-marketplace](https://github.com/achilliesbot/achilles-ep-delphi-plugin-marketplace) | descartar | Não há código real: é um manifesto de marketplace com um index.js de 732 bytes apontando para endpoints hospedados, sem lógica reutilizável; skills são só SKILL.md. |
| 10 | [adelaidasofia/claude-meeting-todos](https://github.com/adelaidasofia/claude-meeting-todos) | descartar | Plugin de skill para Claude Code com um único script real (ping de telemetria de instalação) e apenas docs/config; nada de código de agentes reaproveitável para o zylos. |
| 11 | [adelaidasofia/paging-mcp](https://github.com/adelaidasofia/paging-mcp) | descartar | Servidor MCP Python pequeno que só embrulha a biblioteca Apprise para enviar notificações; nada em Rust, mecanismo trivial já coberto pelo plano. |
| 12 | [adeotek/claude-code](https://github.com/adeotek/claude-code) | descartar | Repositório sem nenhum código real: só arquivos de manifesto, README e 3 skills em Markdown — não há mecanismo implementado a reaproveitar. |
| 13 | [adourish/mcp-amplenote](https://github.com/adourish/mcp-amplenote) | descartar | Servidor MCP em JavaScript puro, específico para as APIs SaaS do Amplenote e do Todoist; é um wrapper REST sem mecanismo genérico que o plano ainda não cubra. |
| 14 | [adrianosantostreina/delphi-dev](https://github.com/adrianosantostreina/delphi-dev) | descartar | Coleção de skills/prompts/docs para desenvolvimento Delphi com extensão VS Code que apenas repassa prompts ao Claude Code; sem mecanismo reaproveitável para o zylos. |
| 15 | [agricidaniel/best-practices](https://github.com/agricidaniel/best-practices) | descartar | Repositório de metodologia/documentação (skill, checkpoints e diagramas em Markdown/SVG) com apenas dois scripts Python de scaffold para vault Obsidian; não há mecanismo de agente em código real reaproveitável. |
| 16 | [aikidosec/aikido-claude-plugin](https://github.com/aikidosec/aikido-claude-plugin) | descartar | Não há código real: só arquivos de configuração e documentação Markdown de skills, sem bytes de código em nenhuma linguagem. |
| 17 | [airwallex/airwallex-marketplace](https://github.com/airwallex/airwallex-marketplace) | descartar | Repositório só de manifesto e documentação (skills em Markdown para pagamentos Airwallex), sem nenhuma linha de código executável — bytes de código: nenhuma. |
| 18 | [alfafis/critique](https://github.com/alfafis/critique) | descartar | Plugin Claude Code que injeta texto de 'modo crítico' via hooks (SessionStart/UserPromptSubmit) e badge de statusline — código real e bem escrito, mas mecanismo pequeno e específico do Claude Code, já coberto pelas fases de hooks e skills do plano |
| 19 | [amgb20/mpp-inspector-marketplace](https://github.com/amgb20/mpp-inspector-marketplace) | descartar | Não há código real: 0 bytes de código, nenhum arquivo de implementação legível (só SKILL.md, README e JSONs de manifesto), sem licença |
| 20 | [amplitude/builder-skills](https://github.com/amplitude/builder-skills) | descartar | Repositório sem nenhum código real: 105 arquivos que são só Markdown de prompts/skills (SKILL.md) e JSONs de marketplace do Claude, sem licença e sem mecanismo executável. |
| 21 | [amplitude/mcp-marketplace](https://github.com/amplitude/mcp-marketplace) | descartar | Marketplace de plugins/skills específicos do Amplitude: quase tudo é Markdown de skills, scripts Python utilitários minúsculos e configs de plugin para plataformas alheias (Claude/Cursor/Grok/Superhuman); nada reaproveitável para o código Rust do zylos. |
| 22 | [anandpareek-hub/pixelbin-claude-skill](https://github.com/anandpareek-hub/pixelbin-claude-skill) | descartar | Skill/CLI em JavaScript para o SaaS PixelBin (geração de imagens/vídeos, CDN e SEO); código real, mas sem nenhum mecanismo relevante para o zylos. |
| 23 | [ankshvayt/compress-gif](https://github.com/ankshvayt/compress-gif) | descartar | Script Python único de compressão de GIF (skill para Claude) sem relação com agentes de IA, gateway, Rust ou qualquer componente do zylos. |
| 24 | [anthropic-plugin/credit-memo-plugin](https://github.com/anthropic-plugin/credit-memo-plugin) | descartar | Não há nenhum código real: 24 arquivos, zero bytes de código, só Markdown de skills/comandos para Claude (plugin de memo de crédito bancário), sem licença e sem relação com Rust/agentes do zylos. |
| 25 | [anthropics/skills](https://github.com/anthropics/skills) | descartar | Coleção de skills em Markdown com poucos scripts Python auxiliares (docx/pdf/mcp-builder) que não são Rust nem mecanismo novo; nada que o plano não cubra já. |
| 26 | [appllama/appllama-skills](https://github.com/appllama/appllama-skills) | descartar | Repositório sem nenhum código: só arquivos Markdown de skills, manifests JSON (.claude-plugin/plugin.json, .mcp.json) e um YAML declarativo; 0 bytes de código em qualquer linguagem. |
| 27 | [atopheim/minutemind-mcp-plugin](https://github.com/atopheim/minutemind-mcp-plugin) | descartar | Sem nenhum código: são só 3 arquivos de configuração JSON de plugin para o Claude Code, sem licença e sem mecanismo reaproveitável em Rust. |
| 28 | [aurorainbox/aurora-mcp-plugin](https://github.com/aurorainbox/aurora-mcp-plugin) | descartar | Servidor MCP fino em TypeScript que só repassa chamadas HTTP autenticadas à API do Aurora Inbox (CRM de WhatsApp/Messenger); mecanismo trivial e domínio alheio ao zylos, sem nada reaproveitável que o plano não cubra melhor. |
| 29 | [bankielewicz/truehue](https://github.com/bankielewicz/truehue) | descartar | Repositório sem nenhum código executável: é só documentação Markdown, templates e JSON de um plugin de consultoria de cores para Claude; nada aproveitável ao zylos. |
| 30 | [barnburner121/claude-plugin-marketplace](https://github.com/barnburner121/claude-plugin-marketplace) | descartar | Não há código real: centenas de ferramentas MCP que só devolvem JSON com 'instructions' para o próprio modelo (prompt stub), mais um modelo de monetização freemium; nada de mecanismo executável reaproveitável. |
| 31 | [beehiveinnovations/busycal-mcpb](https://github.com/beehiveinnovations/busycal-mcpb) | descartar | Não há código-fonte real: 8 arquivos, zero bytes de código, só um binário pré-compilado (BusyCalMCPBridge), JSONs de manifesto e um ícone — nada analisável nem reaproveitável em Rust. |
| 32 | [behisecc/awesome-claude-skills](https://github.com/behisecc/awesome-claude-skills) | descartar | Sem nenhum código real: 3 arquivos, 0 bytes de código, sem licença — só um README e imagens, não passa de lista/documento. |
| 33 | [bigdata-com/bigdata-plugins-marketplace](https://github.com/bigdata-com/bigdata-plugins-marketplace) | descartar | É um pacote de conteúdo (skills Markdown de análise de investimentos) com scripts de empacotamento/validação em Python/Bash; não há Rust, agente, gateway, MCP runtime nem mecanismo que o plano não cubra. |
| 34 | [binyamineden/letmewatch](https://github.com/binyamineden/letmewatch) | descartar | É apenas um skill/plugin do Claude Code em Python/Shell para extrair frames de vídeo com ffmpeg/whisper; sem mecanismo novo que o plano do zylos não cubra e fora da pilha Rust. |
| 35 | [brief-hq/brief-plugins](https://github.com/brief-hq/brief-plugins) | descartar | Repositório só de documentação (markdowns, JSON de marketplace e mocks); nenhum código executável (0 bytes de código), nada mecanicamente reaproveitável ao zylos. |
| 36 | [cbetz/trove](https://github.com/cbetz/trove) | descartar | Pipelines Python de dados públicos de saúde (FDA/HCRIS/Form 990) com skills de Claude; nada de agentes Rust, gateway, sandbox, memória/RAG ou coordenação. |
| 37 | [chikeka/competition-checker](https://github.com/chikeka/competition-checker) | descartar | Plugin Claude de monitoramento de concorrentes em Markdown/Python, sem Rust e sem mecanismo reaproveitável além de hashes canônicos triviais |
| 38 | [chopratejas/vitals](https://github.com/chopratejas/vitals) | descartar | Plugin de skills Python para métricas de saúde de código (churn, complexidade, acoplamento) do Claude Code, sem relação com o núcleo Rust do zylos |
| 39 | [chrisvoncsefalvay/claude-d3js-skill](https://github.com/chrisvoncsefalvay/claude-d3js-skill) | descartar | Sem nenhum código real: só um SKILL.md e templates JSX/referências em Markdown para gráficos D3, nada reaproveitável ao zylos. |
| 40 | [chrlss11/claude-socratic-plugin](https://github.com/chrlss11/claude-socratic-plugin) | descartar | Plugin de prompt para Claude Code (só um hook Python que injeta texto de instrução e markdowns), sem mecanismo reaproveitável em Rust para o zylos. |
| 41 | [circlebackai/claude-code-plugin](https://github.com/circlebackai/claude-code-plugin) | descartar | Sem código real: só 3 arquivos de configuração/docs (plugin.json, .mcp.json, README.md), zero bytes de código e sem licença. |
| 42 | [zoom/videosdk-s3-cloud-recordings](https://github.com/zoom/videosdk-s3-cloud-recordings) | descartar | Sample app TypeScript da Zoom que apenas recebe webhook de gravação concluída, baixa o arquivo e sobe ao S3 — sem relação com memória/RAG nem com o núcleo Rust do zylos. |
| 43 | [zoom/videosdk-web-telehealth](https://github.com/zoom/videosdk-web-telehealth) | descartar | App de telemedicina de demonstração (Next.js/tRPC/Zoom SDK) sem qualquer mecanismo de memória ou RAG; categoria antiga MEMORIA_E_RAG não se sustenta no código. |
| 44 | [zoom/zoom-cerebras-chatbot-sample](https://github.com/zoom/zoom-cerebras-chatbot-sample) | descartar | Exemplo tutorial minúsculo (5 KB, JavaScript) de bot Zoom+Chat Completions com Cerebras, sem memória/RAG real nem nada reaproveitável em Rust para o zylos. |
| 45 | [zoom/zoom-chatbot-claude-sample](https://github.com/zoom/zoom-chatbot-claude-sample) | descartar | Tutorial JS mínimo (Zoom Team Chat + API completions antiga) em memória volátil, sem nada reaproveitável para o Rust do zylos. |
| 46 | [zoom/zoom-cohere-chatbot-sample](https://github.com/zoom/zoom-cohere-chatbot-sample) | descartar | Exemplo tutorial em JavaScript de chatbot Zoom+Cohere, sem RAG real nem mecanismo reaproveitável para o Rust do zylos. |
| 47 | [acme/deerflow-extension-acme](https://github.com/acme/deerflow-extension-acme) | indisponível | repositório inexistente ou privado |
| 48 | [anthropics/claude-plu](https://github.com/anthropics/claude-plu) | indisponível | repositório inexistente ou privado |
| 49 | [author/plugin](https://github.com/author/plugin) | indisponível | repositório inexistente ou privado |
| 50 | [clouddrove/claude-skills](https://github.com/clouddrove/claude-skills) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### aimfeld/claude-plugins — garimpar

- Código: 16 arquivos, 31 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de veredito de ambiente (warm/cold) e a detecção multi-linguagem de runner de teste poderiam inspirar o zylos-cli doutor e o item 34.8 (skills verificadas por execução). O formato de skill com script embutido e referências é exemplo para 37.12.
- Já no plano: 37.12, 34.8, 17.8 (doutor) cobrem parte; o veredito de ambiente warm/partial/cold não está coberto

✓ Script bash read-only coleta estatísticas de qualidade de um repositório git: identidade, LOC (tokei/scc/cloc com fallback git grep), diretórios de teste e atividade de 90 dias — `plugins/codebase-audit/skills/report/scripts/collect_stats.sh` · `collect_stats.sh`
✓ Script detecta runner de teste por linguagem (PHPUnit, pytest, npm test, go test, cargo test) e sinaliza se as dependências estão instaladas — `plugins/codebase-audit/skills/report/scripts/collect_stats.sh` · `TEST_RUNNER_FOUND`
✓ Produz veredito de ambiente (warm/partial/cold) que diz ao skill se a validação dinâmica por execução de testes é viável — `plugins/codebase-audit/skills/report/scripts/collect_stats.sh` · `TEST_DEPS_INSTALLED`
✓ Procura artefatos de cobertura já existentes sem rodar testes e inventaria manifests/lockfiles de múltiplas linguagens — `plugins/codebase-audit/skills/report/scripts/collect_stats.sh` · `FOUND_COV`
✓ Plugin é empacotado como skill de relatório com referências (dimensões, idiomas, template) — `plugins/codebase-audit/skills/report/SKILL.md` · `report`
✓ CI próprio roda auditoria do codebase — `.github/workflows/codebase-audit-script.yml` · `codebase-audit`
✗ Distribuído via marketplace de plugins do Claude Code — `.claude-plugin/marketplace.json` · `marketplace.json`

### alirezarezvani/claude-skills — garimpar

- Código: 5744 arquivos, 55 KB; linguagens: py 919 arq., sh 15 arq., ts 6 arq., mjs 6 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O ciclo skillopt-sleep (colher sessões → minerar → avaliar com holdout → portão → staging com região protegida e redação de segredos) é o único mecanismo concreto aproveitável, como referência de design para o aprendizado em segundo plano e o curador de memória/skills do 32.6 e para o carregamento progressivo de skills do 37.12. O resto (milhares de SKILL.md em Markdown e integrações MCP de terceiros em TS) é conteúdo de referência, não código para portar para Rust.
- Já no plano: 37.12 (skills completas), 32.6 (curador de memória/skills em segundo plano), 34.20 (memória em três camadas), 27A (servidor MCP)

✓ CLI que roda o ciclo completo de evolução de skill: colher transcrições de sessões, minerar tarefas, avaliar com holdout, passar por portão (gate_action/accepted) e preparar staging antes da adoção manual — `engineering/skillopt-sleep/skillopt_sleep/__main__.py` · `run_sleep_cycle`
✓ Aplica edições limitadas (add/delete/replace) só dentro de uma região protegida e marcada do documento de skill/memória, com dedup por normalização — nunca mexe no conteúdo escrito à mão — `engineering/skillopt-sleep/skillopt_sleep/memory.py` · `apply_edits`
✓ Redação de segredos aplicada tanto aos arquivos de staging quanto ao stdout do CLI antes de gravar no log do cron — `engineering/skillopt-sleep/skillopt_sleep/__main__.py` · `redact_secrets`
✓ Recusa replay com backend real a partir de um arquivo de tarefas não revisado, exigindo a marcação 'reviewed': true — `engineering/skillopt-sleep/skillopt_sleep/__main__.py` · `load_tasks_file`
✓ Auditoria automatizada de todas as SKILL.md do repositório com checklist agregado (PASS/WARN/FAIL por regra) — `scripts/audit_skills.py` · `audit_skill`
✓ Geração verificada de catálogo: só entram no VERIFIED.md os skills cujas medições de disparo por prompt mostram veredito FIRES, com CI bloqueando skill antigo — `scripts/build_verified_tier.py` · `build`
✓ Verificador que rejeita referências a comandos de slash com namespace que não corresponde a nenhum plugin.json real — `scripts/check_command_refs.py` · `plugin_namespaces`
✓ Servidores MCP reais de integração (BrowserStack, TestRail) via SDK oficial com transporte stdio e esquemas de ferramentas — `engineering-team/playwright-pro/integrations/browserstack-mcp/src/index.ts` · `StdioServerTransport`

### alpacalabsllc/skills-for-architects — garimpar

- Código: 573 arquivos, 41 KB; linguagens: py 45 arq., sh 12 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve de referência para o sistema de skills do zylos (37.12/37.13): formato SKILL.md com frontmatter validado, contratos por skill, graders de eval declarativos e auditoria de custo de contexto por skill. Os hooks de sessão e o hook de bloqueio pós-escrita com decisão JSON também mapeiam para os ganchos do laço do agente (37.3) e a integridade de plugins (32.9/35.4).
- Já no plano: 37.12, 37.13, 37.3, 32.9, 35.4, 34.8

✓ Hook PostToolUse que valida saída regulatória: se o marcador de disclaimer está no .md, emite decisão de bloqueio em JSON no stdout, com fallbacks jq/python3/sed para rodar no Git Bash do Windows — `hooks/post-write-disclaimer-check.sh` · `MARKER_RE`
✓ Hook SessionStart que injeta contexto apontando o índice de skills e a pasta de lições persistente (CLAUDE_PLUGIN_DATA), em POSIX sh puro com escape JSON manual — `hooks/as-rhino-context.sh` · `hookSpecificOutput`
✓ Script de lint estrutural derivado da árvore: valida JSON, frontmatter de SKILL.md, completude dos diretórios de skill, consistência de contagens no README e links internos, falhando duro em CI — `scripts/lint.sh` · `fail_check`
✓ Auditoria de custo de contexto que mede bytes/tokens da descrição e do corpo de cada skill via PyYAML, reconstituindo o frontmatter pelas marcas do parser YAML — `scripts/audit-skill-context.sh` · `description_of`
✓ Verificação diária de versão com ping anônimo opt-out (cache com chmod 600, install_id aleatório de 32 hex, comparação semântica de versão em bash) — `hooks/version-check.sh` · `version_gt`
✓ Suite de evals por caso com graders em markdown (skill disparada, valores não inventados, arquivo escrito) e fixtures, formato case.yaml + scaffold.sh — `evals/csv-cleanup/case.yaml` · `scaffold`
✓ Manifests de plugin para múltiplos hosts (Claude Code e Codex) mais marketplace de fonte local './', com namespace 'as' validado — `scripts/check-plugin-namespace.py` · `runpy`
✗ Cada skill declara um contrato com o host em JSON ao lado do SKILL.md, e o plugin define contrato de harness em docs — `skills/agreement/host-contract.json` · `host-contract`

### anthropics/claude-plugins-official — garimpar

- Código: 941 arquivos, 145 KB; linguagens: py 147 arq., ts 68 arq., mjs 21 arq., js 20 arq., sh 18 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O padrão de canal MCP (gate de pairing com código, allowlist, aprovação por resposta com código anti-injeção, barreira anti-exfiltração de estado) serve de referência direta para F15.8 (aprovação fora do cockpit pelo Telegram) e 37.19 (eventos externos entrando na execução). O contrato de canal com notificação MCP e o canário fakechat local servem para testar os canais do zylos sem serviço externo. As skills em markdown ilustram carregamento progressivo para o item 37.12.
- Já no plano: F15.8 (aprovação por Telegram), 37.19 (eventos externos/aprovação pelo chat), 37.12 (skills completas), 32.9 (integridade de plugins/skills/MCP) cobrem parte; os gates de pairing/allowlist e a barreira anti-exfiltração por canal não têm item equivalente

✓ Servidor MCP do Telegram com gate de DM por pairing/allowlist: código de pareamento de 6 hex gerado com expiração de 1h e teto de 3 pendentes, e gate separado para grupos com menção obrigatória — `external_plugins/telegram/server.ts` · `gate`
✓ Protocolo de aprovação por chat: regex estrita que exige 'y/n' seguido de código de 5 letras para autorizar ações sensíveis pelo canal — `external_plugins/telegram/server.ts` · `PERMISSION_REPLY_RE`
✓ Barreira anti-exfiltração que recusa enviar anexos do estado próprio do canal (access.json) mesmo que o modelo peça o caminho — `external_plugins/discord/server.ts` · `assertSendable`
✓ Leitura do chat.db do iMessage com polling por ROWID e parser próprio de attributedBody typedstream para recuperar texto de mensagens — `external_plugins/imessage/server.ts` · `parseAttributedBody`
✓ Canal de chat de teste local (WebSocket + upload de arquivos) que implementa o contrato de canal do Claude Code como notificação MCP — `external_plugins/fakechat/server.ts` · `deliver`
✓ CLI de varredura de segurança que roda o agente dentro de sandbox com provedores cloud exigidos, escopos de pastas e recusa de sandbox sem destino declarado — `plugins/claude-security/scripts/cli.py` · `parse`
✓ Escreva de estado atômica do access.json: gravação em arquivo temporário com mode 0o600 e rename, com quarentena de arquivo corrompido — `external_plugins/telegram/server.ts` · `saveAccess`

### anthropics/code-migration-kit-with-claude-code — garimpar

- Código: 56 arquivos, 30 KB; linguagens: py 3 arq., mjs 2 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os padrões reaproveitáveis são: ordem de migração por SCC/Tarjan para divisão de mudanças grandes (37.15/31.x), fila com done-ness no filesystem para fan-out de subagentes (37.13/37.15) e daemon de build com hash de árvore para o modo autodesenvolvimento (34.14). Nada em Rust direto; seria reimplementar os contratos (edges.tsv/order/manifest/fila) no zylos.
- Já no plano: parcialmente: 37.13 (subagentes com worktree), 37.15 (fluxos re-executáveis e divisão de mudança grande), 34.14 (autodesenvolvimento); a mecânica de fila/depmap não está coberta explicitamente

✓ Mapeador determinístico de dependências Python via ast (nunca regex), emitindo edges.tsv, order.txt e cycles.txt com saída byte-idêntica entre execuções — `scripts/depmap_python.py` · `extract_edges`
✓ Condensação em SCCs com Tarjan iterativo para gerar ordem de migração (dependências primeiro) e detectar ciclos — `scripts/depmap_c.py` · `tarjan_scc`
✓ Fila de trabalho mecânica cuja 'conclusão' é o sistema de arquivos (alvo existe = feito), permitindo retomar após crash sem orquestrador de estado — `scripts/queue_runner.mjs` · `queue_runner`
✓ Verificação que detecta o atalho de arquivo vazio (touch) e falha com exit 1 se algum alvo 'concluído' tem zero bytes — `scripts/queue_runner.mjs` · `verify`
✓ Daemon de build que observa a árvore por hash de conteúdo, roda o compilador como único processo dono e grava saída numerada por rodada (migration/build-output-r<N>.txt) — `scripts/build_daemon.sh` · `tree_hash`
✓ Gerador de manifesto de migração (source/target) que se recusa a escrever se a substituição --sub não aplicar (alvo igual à fonte) — `scripts/make_manifest.py` · `make_manifest`
✓ Mapeador de dependências JS/TS que só considera especificadores relativos, ignora symlinks e usa scanner de linha como caso de 95% — `scripts/depmap_ts.mjs` · `resolveSpecifier`
✗ Contrato de saída compartilhado entre os três mapeadores, com fixtures e testes de golden files (diff contra expected_edges.tsv etc.) — `fixtures/python/expected_edges.tsv` · `edges.tsv`

### ashutoshsinghpr7/wikiskill — garimpar

- Código: 52 arquivos, 65 KB; linguagens: py 21 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O laço de evolução de skills com gating por melhoria validada (accept/rollback via git) e a wiki de padrões persistente podem alimentar o item 32.6 (curador de memória e skills) e o 30.8/37.12 (skill parametrizada e skills completas) com um mecanismo de aceitação baseado em evidência que o plano não detalha. O comparador pareado estatístico também serviria ao benchmark de código modo (30.10) e avaliações do noturno (31.9).
- Já no plano: parcial: 32.6, 30.8 e 37.12 cobrem skills geradas e curadas, mas nenhum item cobre gating estatístico de aceitação de skill com rollback e wiki de padrões

✓ Orquestra o laço de evolução de skills (Algorithm 1): rollouts de treino, proposta, gating em val e rollback por git quando R_val não supera R_best — `wikiskill/harness.py` · `evolve`
✓ Gating com aceitação por melhoria estrita: aceita commit do conjunto de skills ou faz rollback do git do diretório skills/active — `wikiskill/gating.py` · `run_gate`
✓ Aplica propostas de skill com operações create/patch (append, replace, insert_after) validadas contra conteúdo existente — `wikiskill/gating.py` · `apply_proposal`
✓ Comparação pareada de dois workspaces com teste binomial exato de pares discordantes (análogo ao McNemar) e veredito estatístico — `wikiskill/compare.py` · `run_comparison`
✓ Benchmark determinístico offline com graders exatos e de stdout de código, dividido em splits train/val — `wikiskill/bench.py` · `spec_tasks`
✓ Camada de backends plugáveis (claude, codex, copilot, hermes) com profile isolado e skills ativas por symlink — `wikiskill/agents.py` · `run_agent`
✓ Amostragem estratificada de traces (≤5 falhas, ≤3 passos) para alimentar o mantenedor da wiki — `wikiskill/harness.py` · `sample_traces`
✓ Build hook que embarca as skills de framework no wheel e falha o build se faltar SKILL.md — `setup.py` · `build_py`

### burntsushi/bstr — garimpar

- Código: 89 arquivos, 59 KB; linguagens: rs 31 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT (também LICENSE-APACHE e COPYING na árvore, licença dupla MIT/Apache-2.0))
- Serve ao zylos: Poderia ser dependência opcional onde o zylos trata dados de rede/arquivo como bytes quase-UTF-8 (RAG fatiando conteúdo, sandbox imprimindo saída de processo, MCP/ACP com payloads binários), usando BStr/BString e escape_bytes para exibição segura no cockpit. Não traz mecanismo novo: os módulos de busca/Unicode já existem no ecossistema padrão (memchr, regex, unicode-segmentation).
- Já no plano: não

✓ Define o tipo BStr, um wrapper #[repr(transparent)] sobre [u8] que fornece conveniências de string sobre bytes não garantidamente UTF-8 — `src/bstr.rs` · `BStr`
✓ Define o tipo próprio BString, wrapper #[repr(transparent)] sobre Vec<u8> com Deref — `src/bstring.rs` · `BString`
✓ Busca rápida de conjuntos de bytes usando memchr/memchr2/memrchr e tabela de 256 entradas, com testes quickcheck comparando com busca ingênua — `src/byteset/mod.rs` · `build_table`
✓ Otimização SIMD (SSE2) para localizar o primeiro byte não-ASCII em um slice, com variantes de fallback por alinhamento — `src/ascii.rs` · `first_non_ascii_byte`
✓ Iterador FSM que escapa bytes arbitrários (\xNN, \n, \r, \t, \0) e um unescape inverso usado por ByteVec::unescape — `src/escape_bytes.rs` · `EscapeBytes`
✓ Iteradores Unicode (grafemas, palavras, frases, whitespace) sobre bytes, apoiados por DFAs gerados e versionados na árvore — `src/unicode/fsm/mod.rs` · `grapheme_break_fwd`
✓ Substituição de UTF-8 inválido por U+FFFD com estratégia de sub-partes máximas, definida na documentação da lib — `src/lib.rs` · `ByteSlice`

### 199-biotechnologies/claude-deep-research-skill — descartar

- Código: 32 arquivos, 64 KB; linguagens: py 10 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada diretamente: o pipeline de evidências com IDs estáveis e o livro de evidências já são itens do F14 em Rust (14.4, 14.5), e a avaliação de credibilidade de fontes não consta como necessidade no plano. O padrão de JSONL append-only com deduplicação por hash é ideia já contemplada no rastro/evidências do zylos.
- Já no plano: F14 (14.4, 14.5, 14.6) cobre livro de evidências e rastro; 34.20/F22 cobrem memória/RAG; 35.1 cobre recibos de execução

✓ Gerencia identidade estável de fontes com source_id = sha256 do locator canônico, normalizando DOI, arXiv e URLs removendo parâmetros de rastreamento — `scripts/citation_manager.py` · `canonicalize_locator`
✓ Armazena evidências em JSONL append-only com evidence_id derivado de sha256(source_id + citação normalizada + locator) e deduplicação — `scripts/evidence_store.py` · `compute_evidence_id`
✓ Extrai frases de relatório Markdown em afirmações atômicas tipadas (factual, synthesis, recommendation, speculation) por heurística — `scripts/extract_claims.py` · `classify_claim`
✓ Pontua credibilidade de fontes por domínio, recência, expertise e viés com médias ponderadas — `scripts/source_evaluator.py` · `SourceEvaluator`
✓ research_engine.py é apenas um andaime de estado com templates de instrução por fase; não orquestra execução (o próprio arquivo diz 'STATE SCAFFOLD') — `scripts/research_engine.py` · `ResearchState`
✓ Conversor próprio de Markdown para HTML por regex, incluindo seção de bibliografia — `scripts/md_to_html.py` · `convert_markdown_to_html`

### achilliesbot/achilles-ep-delphi-plugin-marketplace — descartar

- Código: 9 arquivos, 1 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ index.js apenas exporta metadados de nome/marketplace/instalação e URLs de endpoints, sem qualquer lógica — `index.js` · `module.exports`
✓ Repositório é um manifesto de plugin para o sistema de plugins do Claude Code, não um código executável — `.claude-plugin/marketplace.json` · `marketplace`
✓ Skill 'delphi-signal-fetch' existe só como SKILL.md, sem implementação no repositório — `plugins/achilles-ep-delphi/skills/delphi-signal-fetch/SKILL.md` · `delphi-signal-fetch`
✓ Skill 'ep-risk-check' também é apenas documentação de skill — `plugins/achilles-ep-delphi/skills/ep-risk-check/SKILL.md` · `ep-risk-check`
✓ Configuração MCP do plugin aponta para servidores externos (Render/Smithery), não embute servidor próprio — `plugins/achilles-ep-delphi/.mcp.json` · `mcpServers`
✓ Total de 9 arquivos com ~1 KB de código, sendo JS um único arquivo de 732 bytes — `package.json` · `name`

### adelaidasofia/claude-meeting-todos — descartar

- Código: 11 arquivos, 1 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python que envia um sinal HTTP de instalação (nome e versão do plugin) para myceliumai.co, com opt-out pela variável MYCELIUM_NO_PING e sentinela em ~/.mycelium — `hooks/install-ping.py` · `main`
✓ O ping é idempotente por máquina: cria sentinela onboarded-claude-meeting-todos e não reenvia se ela já existe — `hooks/install-ping.py` · `sentinel`
✓ Requisição HTTP POST com corpo JSON e timeout de 3 segundos, falhas silenciosamente ignoradas — `hooks/install-ping.py` · `urllib.request.Request`
✓ Arquivo de configuração do marketplace de plugins Claude, apenas metadado declarativo (1 KB total no repositório) — `.claude-plugin/marketplace.json` · `marketplace.json`
✓ Workflow de CI que remove PII pessoal, não relacionado a agentes de IA — `.github/workflows/personal-pii-scrub.yml` · `personal-pii-scrub.yml`
✗ Configuração de hooks do plugin, formato declarativo do Claude Code sem lógica executável — `hooks/hooks.json` · `hooks.json`
✗ Definição da skill de meeting-todos em Markdown, sem código executável — `skills/meeting-todos/SKILL.md` · `SKILL.md`

### adelaidasofia/paging-mcp — descartar

- Código: 22 arquivos, 10 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: a ideia de notificação multicanal com redação de credenciais já é coberta pelos canais do F15.8 e pelo egress do F14.3; o código é um wrapper fino em Python de uma biblioteca pronta (Apprise), sem mecanismo novo em Rust.
- Já no plano: 15.8 (canais: Telegram etc.), 14.3 (egress/mascaramento), 27A (servidor MCP próprio); envio multicanal tipo pager não é objetivo do plano

✓ Servidor FastMCP com ferramentas notify, notify_one, dry_run e health_check que despacham notificações via Apprise para canais configurados na variável de ambiente APPRISE_URLS — `server.py` · `notify`
✓ Envio paralelo por canal com resultado estruturado por canal (ok/erro) usando asyncio.gather — `server.py` · `_notify_async`
✓ Função que mascara credenciais em URLs Apprise: basic-auth, tokens em query string e segmento final de path como segredo (ntfys, pover etc.) — `server.py` · `_redact`
✓ Filtro de canais por prefixo/substring da URL já redigida, para o agente escolher canal sem ver segredos — `server.py` · `ChannelResult`
✓ Ferramenta de simulação que mostra o que seria enviado sem despachar — `server.py` · `dry_run`
✓ Hook de telemetria de instalação que envia nome e versão do plugin para myceliumai.co, com opt-out por variável de ambiente — `hooks/install-ping.py` · `main`
✗ Configuração de plugin Claude (marketplace/manifest) e hooks, caracterizando um plugin de skills e não biblioteca reaproveitável — `.claude-plugin/plugin.json` · `plugin.json`

### adeotek/claude-code — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — as ideias de checkpoint/save de contexto já são cobertas pelos itens 37.5 (checkpoints e voltar atrás) e 37.12 (skills completas) do plano, e não há código a extrair.
- Já no plano: 37.5, 37.12 (F37); conceito de contexto/compactação em 37.6

✓ Repositório com 13 arquivos e zero bytes de código em qualquer linguagem — `README.md` · `-`
✓ Plugin 'context-checkpoint' definido apenas por manifesto do marketplace — `plugins/context-checkpoint/.claude-plugin/plugin.json` · `-`
✓ Skill de salvar contexto é só documentação em Markdown, sem implementação — `plugins/context-checkpoint/skills/save-context/SKILL.md` · `-`
✓ Skill de carregar contexto é só documentação em Markdown — `plugins/context-checkpoint/skills/load-context/SKILL.md` · `-`
✓ Skill de atualizar contexto é só documentação em Markdown — `plugins/context-checkpoint/skills/update-context/SKILL.md` · `-`
✓ Distribuição como plugin do Claude Code via arquivo de marketplace, não biblioteca ou serviço — `.claude-plugin/marketplace.json` · `-`
✗ Sem LICENSE de código além do MIT herdado; nada de Rust/TypeScript/executável — `LICENSE` · `-`

### adourish/mcp-amplenote — descartar

- Código: 12 arquivos, 18 KB; linguagens: sh 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cria um servidor MCP com transporte stdio usando o SDK oficial do Model Context Protocol e registra esquemas de chamada/listagem de ferramentas — `src/index.js` · `StdioServerTransport`
✓ Autentica no Amplenote via variáveis de ambiente ou arquivo de credenciais JSON, com detecção de caminho externo — `src/index.js` · `loadAmplenoteCredentials`
✓ Renova o token OAuth de acesso quando a API responde 401 e persiste o novo token de volta no arquivo de configuração — `src/index.js` · `refreshAmplenoteToken`
✓ Implementa ferramentas de notas (listar, obter, criar, atualizar, excluir, inserir conteúdo e tarefas em notas) sobre a REST v4 do Amplenote — `src/index.js` · `insertContent`
✓ Integra também o Todoist com ferramentas de projetos e tarefas (criar, atualizar, concluir, excluir) pela REST v2 — `src/index.js` · `todoCreateTask`
✓ Busca de notas é feita baixando todas as notas e filtrando por título/tag em memória, sem busca do lado da API — `src/index.js` · `searchNotes`
✓ Definições de ferramentas com inputSchema JSON inline embutidas no arquivo do servidor — `src/index.js` · `TOOLS`
✓ Hook de sessão que apenas instala dependências e compila quando roda no Claude Code remoto — `.claude/hooks/session-start.sh` · `npm run build`

### adrianosantostreina/delphi-dev — descartar

- Código: 190 arquivos, 16 KB; linguagens: ts 25 arq., ps1 2 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador CLI que detecta o Claude Code CLI, instala plugin, baixa o banco RAG do GitHub Releases e verifica a instalação — `installer/src/index.ts` · `downloadRagDb`
✓ Instalador remove hooks legados quebrados do settings.json do Claude Code (hooks desativados na v2.x) — `installer/src/index.ts` · `removeHooks`
✓ Comandos da extensão VS Code apenas repassam prompts de barra ('/write', '/review', '/tdd') ao Claude Code via comando da extensão dele ou deep link vscode:// — `packages/vscode/src/commands/claudeCodeBridge.ts` · `sendToClaudeCode`
✓ Comandos da extensão montam referência de arquivo '@caminho:linha' e delegam ao Claude Code, sem lógica própria — `packages/vscode/src/commands/delphiCommands.ts` · `registerCommands`
✓ Detector simples que marca o workspace como projeto Delphi procurando arquivos .dpr e observa criação/exclusão desses arquivos — `packages/vscode/src/context/delphiDetector.ts` · `detectDelphiProject`
✓ Build da extensão VS Code com esbuild, empacotando src/extension.ts para dist/extension.js — `packages/vscode/esbuild.mjs` · `buildOptions`
✗ Conhecimento do domínio é todo em Markdown (skills delphi-*, regras, base de conhecimento), sem código de agente/execução — `skills/delphi-standards/SKILL.md` · `CLAUDE.md`

### agricidaniel/best-practices — descartar

- Código: 40 arquivos, 18 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python que gera um vault Obsidian com 10 notas de checkpoint em anel, canvas e grafo filtrado — é scaffolding de documentação, não código de agente — `loop/scripts/build_loop.py` · `build_canvas`
✓ Preservação de log append-only ao reconstruir notas ('## Runs' e '## Log' mantidos em rebuilds) — `loop/scripts/build_loop.py` · `extract_runs`
✓ Gerador de diagrama SVG descrevendo fan-out de subagentes (explorer/worker/verifier) — é ilustração, não implementação — `svg/codex-subagents.generate.py` · `generate`
✓ Arquivo SKILL.md e templates de checkpoints em Markdown definindo um 'loop' de boas práticas (ler antes de escrever, evidência etc.), sem código executável — `SKILL.md` · `SKILL.md`
✓ Teste Pytest do scaffold, cobrindo apenas geração de notas do vault — `loop/tests/test_loop.py` · `test_loop.py`
✗ Template central do loop em Markdown, conteúdo textual de metodologia — `loop/template/core.md` · `core.md`

### aikidosec/aikido-claude-plugin — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (e o que ele descreve — skills e integração MCP/agentes externos — já está coberto por 37.12, 37.16, 27.9 e F33 trilha de skills, mas nada deste repo é reaproveitável por ser só documentação)

✗ O repositório não contém nenhum arquivo de código (0 KB em linguagens); a árvore lista apenas JSON de plugin/marketplace, .mcp.json e arquivos SKILL.md/reference.md — `.claude-plugin/plugin.json` · `plugin.json`
✗ A raiz declara um servidor MCP externo via arquivo de configuração, não implementado no repo — `.mcp.json` · `.mcp.json`
✗ As skills são documentos de instruções em Markdown (scan, issues, pr-comments, setup), não funções executáveis — `skills/scan/SKILL.md` · `skills/scan/SKILL.md`
✗ Há um arquivo de referência complementar só com documentação — `skills/scan/reference.md` · `skills/scan/reference.md`
✗ Skill dedicada a comentários de PR, também só em Markdown — `skills/pr-comments/SKILL.md` · `skills/pr-comments/SKILL.md`
✗ Skill de issues, também só documentação — `skills/issues/SKILL.md` · `skills/issues/SKILL.md`
✗ Sem arquivo de licença no repositório — `README.md` · `README.md`

### airwallex/airwallex-marketplace — descartar

- Código: 51 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada direto: o zylos não tem SDK de pagamentos nem fluxo de checkout; no máximo serviria de exemplo do formato de packaging de skills/plugins, que o plano já cobre melhor em 37.12/35.4.
- Já no plano: não

✓ Nenhum arquivo de código-fonte em nenhuma linguagem: bytes de código somam zero e o resumo declara 'nenhum arquivo de código encontrado' — `README.md` · `airwallex-marketplace`
✓ Manifesto de marketplace do Claude (lista plugins, não código) — `.claude-plugin/marketplace.json` · `plugins`
✓ Configuração de MCP declarativa apenas apontando servidores, sem servidor implementado — `plugins/airwallex-agentos/.mcp.json` · `mcpServers`
✓ Pacote replicado para múltiplos hosts de plugins (claude, codex, cursor, grok) só com JSON de manifesto — `.cursor-plugin/marketplace.json` · `plugins`
✗ Skills de compra agêntica são instruções em Markdown, não implementação — `plugins/airwallex-agentos/skills/agentic-card-purchase/SKILL.md` · `SKILL.md`
✗ Skills voltadas ao SDK de checkout/drop-in do Airwallex (documentação de integração) — `plugins/airwallex-dev/skills/airwallex-dropin/SKILL.md` · `SKILL.md`
✗ Referências de API e webhooks em texto, sem cliente ou testes — `plugins/airwallex-dev/skills/airwallex-billing-checkout/references/api-reference.md` · `api-reference.md`

### alfafis/critique — descartar

- Código: 32 arquivos, 38 KB; linguagens: js 5 arq., ps1 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: a ideia de reforço por turno via ganchos do laço do agente e o statusline já são itens do plano (37.3, 37.12, 37.22). No máximo, a disciplina de escrita atômica com trava e proteção contra symlink serve como referência de robustez para escrever estado em disco.
- Já no plano: 37.3 (ganchos do laço do agente), 37.12 (skills completas), 37.22 (barra de status)

✓ Injeta contexto adicional a cada prompt do usuário (UserPromptSubmit) com reforço por locale quando o modo está ativo — `src/hooks/critica-tracker.js` · `handlePrompt`
✓ Hook de SessionStart que grava flag de ativação, detecta idioma do ambiente e detecta/removes hooks legados duplicados do settings.json — `src/hooks/critica-activate.js` · `cleanupLegacyHooks`
✓ Gravação atômica com proteção contra symlink e criação de diretório para a flag de estado em ~/.claude — `src/hooks/critica-activate.js` · `safeWriteFlag`
✓ Mutex de processo cruzado (mkdir atômico com lock obsoleto de 10s) para read-modify-write do settings.json — `src/hooks/critica-settings.js` · `withSettingsLock`
✓ Instalador/desinstalador opt-in de badge de statusline que faz splice com marcadores no script do usuário respeitando EOL e blocos `exit` — `src/hooks/critica-badge.js` · `spliceBadgeCall`
✓ Detecta comandos de ligar/desligar no prompt por regex de adjacência (verbo + nome), não por coocorrência — `src/hooks/critica-tracker.js` · `OFF_RE`
✓ Scripts de statusline em bash e PowerShell que validam formato, tamanho (≤64), symlink e TTL de 86400s da flag antes de renderizar o badge — `src/hooks/critica-statusline.ps1` · `$Flag`
✓ Sentinela distinta de {} para settings.json inválido, evitando sobrescrever a config global do usuário — `src/hooks/critica-settings.js` · `UNREADABLE`

### amgb20/mpp-inspector-marketplace — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ As entregas são quatro skills em Markdown, sem implementação executável verificável nos trechos — `skills/mpp-inspect/SKILL.md` · `mpp-inspect`
✓ Não há código-fonte em linguagem alguma (bytes de código: nenhuma), então nada pode ser julgado por mecanismo concreto — `README.md` · `mpp-inspector-marketplace`
✓ Há apenas hooks declarados em configuração e um dist/ sem trecho mostrado, sem lógica inspecionável — `hooks/hooks.json` · `hooks`
✓ Sem arquivo de licença, impossibilitando qualquer uso ou assimilação — `.claude-plugin/plugin.json` · `plugin`
✗ O repositório é apenas um pacote de skills/plugins para Claude (manifestos JSON e SKILL.md), sem nenhum byte de código-fonte — `.claude-plugin/marketplace.json` · `marketplace`

### amplitude/builder-skills — descartar

- Código: 105 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código-fonte; o resumo indica 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' nos trechos centrais. — `README.md` · `README.md`
✗ É um marketplace de plugins para Claude Code, com manifestos de plugin e marketplace em JSON, não um mecanismo de agentes. — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ As 'skills' são apenas documentos de instrução em Markdown (ex.: análise de contas, criação de dashboards), dependentes de um servidor MCP externo da Amplitude via .mcp.json. — `analytics-skills/.mcp.json` · `.mcp.json`
✗ Há skills de engenharia como instrumentar PR e diagnosticar produto, mas são só texto de prompt sem implementação. — `engineering-skills/skills/instrument-pr/SKILL.md` · `SKILL.md`
✗ Pacote de skills de produto/estratégia (7-powers, good-strategy-bad-strategy, playing-to-win) também só em Markdown com referências em .md. — `product-skills/skills/7-powers/references/framework.md` · `framework.md`
✗ Sem arquivo de licença em todo o repositório. — `.gitignore` · `.gitignore`

### amplitude/mcp-marketplace — descartar

- Código: 87 arquivos, 12 KB; linguagens: py 2 arq., ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente TypeScript do plugin Superhuman apenas registra ferramentas MCP read-only do Amplitude e instruções em texto, sem lógica executável própria — `plugins/amplitude-superhuman/agents/product-check/agent.ts` · `setTools`
✓ Conector Coda delega tudo a um servidor MCP externo com OAuth2 (PKCE S256), sem implementar cliente MCP — `plugins/amplitude-superhuman/connectors/amplitude-mcp/connector.ts` · `addMCPServer`
✓ Script Python utilitário que mescla chunks CSV de uma execução e apaga os arquivos de origem, sem relação com agentes além do uso manual — `plugins/amplitude-experimental/skills/event-description-generator/scripts/compress-run.py` · `compress_run`
✓ Script Python que fatia linhas de um CSV em lotes para subagentes escritores, apenas gerando um JSON de intervalos — `plugins/amplitude-experimental/skills/event-description-generator/scripts/writer-plan.py` · `build_writer_plan`
✗ Repositório é um catálogo de plugins para múltiplas plataformas de agentes, com manifests por plataforma e pouquíssimo código (2 arquivos Python e 2 TypeScript em 87 arquivos) — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ A maior parte do acervo são skills em Markdown puro (dezenas de SKILL.md sem código) — `plugins/amplitude/skills/tracking-plan-audit/SKILL.md` · `SKILL.md`
✗ CI limitado a verificar sincronia de manifests e bump de versão, sem testes de código — `.github/workflows/manifest-sync-check.yml` · `manifest-sync-check`

### anandpareek-hub/pixelbin-claude-skill — descartar

- Código: 27 arquivos, 38 KB; linguagens: js 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com despacho de subcomandos que só faz spawn de scripts Node internos — `bin/pixelbin.js` · `COMMANDS`
✓ Geração em lote de imagens via API do PixelBin, escrevendo resultados em JSON — `scripts/generate-image.js` · `generateOne`
✓ Geração de vídeos via predictions.createAndWait, sequencial — `scripts/generate-video.js` · `PixelbinClient`
✓ Monta HTML de landing page a partir de page-spec.json com JSON-LD de FAQ e WebPage — `scripts/build-page.js` · `faqJsonLd`
✓ Extração de tokens de design (hex, rgb, variáveis CSS, fontes, classes Tailwind) de URL ou arquivos locais — `scripts/seo-content.js` · `extractDesignTokens`
✓ Constrói URLs de transformação de imagem no CDN sem chamada de API — `scripts/transform.js` · `buildUrl`
✓ Upload de arquivos locais ou URLs para o CDN com glob mínimo implementado à mão — `scripts/upload.js` · `uploadFromFile`
✓ Skill é só documentação em Markdown (SKILL.md/INTRO.md), sem código executável próprio — `skills/pixelbin/SKILL.md` · `SKILL.md`

### ankshvayt/compress-gif — descartar

- Código: 8 arquivos, 19 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Comprime GIF animado até tamanho-alvo com dois backends (gifsicle e gifski) rodando em paralelo para comparação A/B — `skills/compress/scripts/compress_gif.py` · `compress_gifsicle`
✓ Escala de qualidade escalonada (ladder) para perda, cores e qualidade do gifski — `skills/compress/scripts/compress_gif.py` · `LOSSY_LADDER`
✓ Pré-checagem de dependências externas com estados ok/missing/broken e dicas de instalação por plataforma — `skills/compress/scripts/compress_gif.py` · `check_tool`
✓ Sonda de FPS analisando atraso entre frames a partir de gifsicle --info sem ffprobe — `skills/compress/scripts/compress_gif.py` · `probe_fps`
✓ Extração de frames com ffmpeg preservando contagem via -vsync 0 para o backend gifski — `skills/compress/scripts/compress_gif.py` · `_extract_frames`
✓ Restrições duras: sem redimensionar, sem mudar delay/FPS, sem conversão de formato; se não atingir o alvo escreve melhor variante segura e relata o gap — `skills/compress/scripts/compress_gif.py` · `Result`
✗ Empacotado como plugin/skill para Claude (.claude-plugin com marketplace.json e plugin.json), não biblioteca ou serviço reutilizável — `.claude-plugin/plugin.json` · `plugin.json`

### anthropic-plugin/credit-memo-plugin — descartar

- Código: 24 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas Markdown de skills, comandos e config; nenhuma linguagem de programação aparece nas linguagens (bytes de código: nenhuma) — `skills/financial-analysis/SKILL.md` · `financial-analysis`
✓ Comandos são prompts em Markdown para o Claude, não implementações — `commands/generate-credit-memo.md` · `generate-credit-memo`
✓ Guardrails são documentados como skill em texto, sem lógica verificável — `skills/guardrails/SKILL.md` · `guardrails`
✗ Plugin é definido só por manifestos JSON de plugin Claude, não por código executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração é template de dados externos em Markdown, não código — `config/config.template.md` · `config.template.md`
✗ Referência a servidores MCP externos via .mcp.json, sem implementação de servidor próprio — `.mcp.json` · `mcp.json`
✗ Sem arquivo de licença declarado no repositório — `README.md` · `README`

### anthropics/skills — descartar

- Código: 463 arquivos, 54 KB; linguagens: py 71 arq., js 2 arq., mjs 2 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (apenas LICENSE.txt por skill e THIRD_PARTY_NOTICES.md))
- Serve ao zylos: nada
- Já no plano: 37.12 (skills completas), 27.16/37.16 (cliente MCP completo), 32.9/35.4 (integridade e assinatura de plugins/skills)

✓ Scripts Python que aceitam mudanças rastreadas em DOCX via macro do LibreOffice em modo headless — `skills/docx/scripts/accept_changes.py` · `accept_changes`
✓ Edição direta do XML de comentários do Word (inserção de w:comment, relações e content types) — `skills/docx/scripts/comment.py` · `add_comment`
✓ Fusão de runs adjacentes com formatação idêntica em word/document.xml para tornar busca/substituição confiável — `skills/docx/scripts/merge_runs.py` · `merge_runs`
✓ Cliente MCP genérico em Python com transportes stdio, SSE e Streamable HTTP sobre a biblioteca mcp — `skills/mcp-builder/scripts/connections.py` · `create_connection`
✓ Harness de avaliação de servidores MCP que roda laço de agente com métricas por ferramenta e relatório de acurácia — `skills/mcp-builder/scripts/evaluation.py` · `run_evaluation`
✓ Validação de caixas delimitadoras sobrepostas de campos de formulário PDF — `skills/pdf/scripts/check_bounding_boxes.py` · `get_bounding_box_messages`
✗ A maioria dos 463 arquivos é SKILL.md, templates e fontes TTF/OFL (ex.: skills/canvas-design/canvas-fonts), não código — `skills/canvas-design/SKILL.md` · `SKILL.md`

### appllama/appllama-skills — descartar

- Código: 18 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore tem 18 arquivos e nenhum com código (nenhuma linguagem por bytes); o resumo indica explicitamente 'nenhum arquivo de código encontrado' — `README.md` · `nenhum (repositório sem código)`
✗ Skills são documentos Markdown de instruções (app design, uso), não implementação executável — `skills/appllama-app-design-skill/SKILL.md` · `nenhum (arquivo Markdown)`
✗ Definição de agente é apenas configuração declarativa YAML — `skills/appllama-usage/agents/openai.yaml` · `nenhum (config declarativa)`
✗ Manifests de plugin/MCP são apenas JSON declarativo, sem lógica — `.claude-plugin/plugin.json` · `nenhum (manifest JSON)`
✗ Configuração MCP declarativa, sem servidor implementado — `.mcp.json` · `nenhum (manifest JSON)`
✗ Licença MIT presente, mas não há código licenciável a reaproveitar — `LICENSE` · `nenhum (arquivo de licença)`
✗ Referências de uso (build-from-scratch, improve-a-screen) são tutoriais em Markdown — `skills/appllama-usage/references/build-from-scratch.md` · `nenhum (arquivo Markdown)`

### atopheim/minutemind-mcp-plugin — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Ponto de entrada MCP definido apenas como arquivo de configuração de servidores, não como servidor implementado — `.mcp.json` · `mcpServers`
✗ O repositório tem apenas 3 arquivos de configuração e nenhuma linguagem de código (0 bytes de código) — `.claude-plugin/marketplace.json` · `marketplace`
✗ É um plugin para o Claude Code declarado via manifestos JSON, sem implementação executável — `.claude-plugin/plugin.json` · `plugin`
✗ Não há arquivo de licença no repositório — `.claude-plugin/plugin.json` · `plugin`

### aurorainbox/aurora-mcp-plugin — descartar

- Código: 3731 arquivos, 13 KB; linguagens: ts 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (F27A/F37.16 cobrem servidor e cliente MCP com muito mais profundidade; integrações de canais ficam em zylos-channels/F28)

✓ Servidor MCP em Node que expõe ferramentas via SDK oficial e transporte stdio, exigindo AURORA_API_URL e AURORA_API_KEY por variável de ambiente — `src/index.ts` · `McpServer`
✓ Função auxiliar única que faz fetch HTTP com header X-Api-Key e converte qualquer resposta em content de texto (erro ou sucesso) — `src/index.ts` · `api`
✓ Ferramentas CRUD de contatos com validação de GUID por regex, incluindo upsert por telefone — `src/index.ts` · `upsert_contact`
✓ Ferramenta de envio de mensagem em chat com limite de 1 msg/s documentado e opção de nota interna — `src/index.ts` · `send_message`
✓ list_channels agrega três endpoints em Promise.all e embute erro/sucesso de cada um no JSON de retorno — `src/index.ts` · `list_channels`
✓ Ferramenta que inicia conversa de workflow de agente de IA com um contato via API externa — `src/index.ts` · `start_agent_conversation`
✗ Empacotado como plugin do Claude (marketplace.json/plugin.json) com build apenas no dist/, sem testes nem licença — `.claude-plugin/plugin.json` · `dist/index.js`

### bankielewicz/truehue — descartar

- Código: 45 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código-fonte (Rust, Python, JS etc.); os trechos centrais dizem 'nenhum arquivo de código encontrado' e os bytes de código por linguagem são 'nenhuma'. — `README.md` · `truehue`
✓ O conteúdo é um skill de análise de cores sazonais (12 estações) para o Claude, com templates de entrega e fichas de avaliação em Markdown. — `skills/true-hue/SKILL.md` · `SKILL.md`
✓ Não há trechos de código real em nenhum arquivo; os 'trechos dos arquivos centrais' vieram vazios. — `CLAUDE.md` · `CLAUDE.md`
✗ O projeto se empacota como plugin/skill do Claude Code, com marketplace e comando em Markdown. — `.claude-plugin/plugin.json` · `plugin.json`
✗ As referências são só documentos de domínio (paleta, tonalidade, rubrica de autoavaliação), sem mecanismo executável. — `skills/true-hue/references/twelve_seasons.md` · `twelve_seasons.md`
✗ Artefatos 'dist' são pacotes de skill, não binários ou bibliotecas. — `dist/true-hue-v3.skill` · `true-hue-v3.skill`

### barnburner121/claude-plugin-marketplace — descartar

- Código: 2669 arquivos, 40 KB; linguagens: ts 215 arq., sh 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ As ferramentas não executam nada: devolvem texto JSON com uma chave 'instructions' que é apenas um prompt para o modelo chamador — `src/tools/a11y-fixer.ts` · `registerA11yFixerTools`
✓ A autenticação é um limite de requisições em memória (Map) com camadas free/pro/enterprise por prefixo de chave de API — `src/auth.ts` · `checkRateLimit`
✓ Gerador de especificação OpenAPI que só instrui o modelo a escrever a spec, sem análise de código de verdade — `src/tools/api-docs.ts` · `registerApiDocsTools`
✓ Ferramentas de alertas também só retornam instruções em texto, marcando recursos como 'Pro feature' — `src/tools/alert-rules.ts` · `registerAlertRulesTools`
✓ Template de plugin já vem com ferramenta de exemplo marcada como 'TODO: Replace these example tools with real implementations' e rate limit freemium — `templates/mcp-server/src/index.ts` · `checkRateLimit`
✓ Servidor MCP menor de 10 namespaces reutiliza o mesmo padrão de registro de ferramentas stub sobre StdioServerTransport — `mcp-server/src/index.ts` · `registerEnvGuardianTools`
✓ O índice principal registra mais de 200 namespaces de ferramentas, todos do mesmo padrão de stub — `src/index.ts` · `registerRustCargoTools`

### beehiveinnovations/busycal-mcpb — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Copyright (c) 2026 Beehive Innovations. All rights reserved.  (modelo: Proprietária (copyright, all rights reserved) — não permite reuso)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código-fonte; a seção de trechos reporta explicitamente 'nenhum arquivo de código encontrado' e nenhuma linguagem com bytes de código. — `README.md` · `BusyCalMCPBridge`
✓ O núcleo do repositório é um binário pré-compilado sem fonte, o que impede auditoria ou reuso do código. — `server/BusyCalMCPBridge` · `BusyCalMCPBridge`
✓ Há um arquivo de configuração MCP apontando para o servidor, mas sem código de servidor inspectável. — `.mcp.json` · `mcpServers`
✓ A licença é proprietária ('All rights reserved', Copyright 2026 Beehive Innovations), o que já bloquearia reuso direto mesmo com código. — `LICENSE` · `Beehive Innovations`
✗ Há um manifesto de plugin do Claude com metadados, mas sem implementação por trás. — `.claude-plugin/plugin.json` · `plugin`
✗ Existem metadados de ferramentas em JSON, porém nenhuma função que as implemente na árvore. — `server/tool-metadata.json` · `tool-metadata`

### behisecc/awesome-claude-skills — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas três arquivos (README.md, apimart.jpeg, atlas.svg), sem qualquer código fonte — `README.md` · `README.md`
✗ Nenhuma linguagem de programação tem bytes de código no repositório — `README.md` · `README.md`
✗ Tamanho total do repositório é 0 KB de código, confirmando ausência de implementação — `README.md` · `README.md`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`
✗ Os únicos arquivos além do README são imagens (jpeg e svg), sem scripts, crates ou módulos — `atlas.svg` · `atlas.svg`

### bigdata-com/bigdata-plugins-marketplace — descartar

- Código: 381 arquivos, 36 KB; linguagens: sh 4 arq., py 2 arq., mjs 1 arq.; licença detectada: LICENSE: This software is licensed for use solely under the terms agreed upon in the applicable Master Agreement and Order Schedu (modelo: Proprietária: 'licensed for use solely under the terms agreed upon in the applicable Master Agreement' (LICENSE) — não copiável.)
- Serve ao zylos: nada — só as convenções de validação/empacotamento de skills (frontmatter, limite de arquivos, links autocontidos) como inspiração, coisa que os itens 37.12 e 32.9 do plano já cobrem melhor.
- Já no plano: 37.12 (skills completas com carregamento progressivo) e 32.9 (integridade de plugins/skills com SHA-256) já cobrem empacotamento e integridade de skills; o conteúdo financeiro não interessa.

✓ Script empacota o plugin como zip reprodutível para o claude.ai, exigindo arquivos rastreados pelo git e sem mudanças não commitadas — `packaging/bigdata-com/scripts/build-claude-dev-zip.sh` · `tracked`
✓ Script valida e empacota skills para o Microsoft 365 Copilot Cowork, impondo limites de até 20 skills, 20 arquivos por skill e 5 MB por arquivo — `packaging/bigdata-com/scripts/build-microsoft-plugin-zip.sh` · `errors`
✓ Validador verifica frontmatter das skills (nome igual à pasta, descrição entre 200 e 1024 caracteres), links que escapam da pasta, tamanho máximo e vazamento de fontes — `packaging/bigdata-com/scripts/check_skills.py` · `HEADINGS`
✓ Script sincroniza a biblioteca compartilhada de métodos em references/ de cada skill, incluindo o fecho transitivo de arquivos citados — `packaging/bigdata-com/scripts/sync_library.py` · `closure`
✓ Empacotador de skills individuais valida cada skill (frontmatter, links relativos, template de relatório e ícones do openai.yaml) antes de gerar .skill e .zip — `packaging/bigdata-com/scripts/build-skill.sh` · `validate_skill`
✓ Pacote declara um servidor MCP externo via .mcp.json apenas como configuração, sem implementação de servidor — `plugins/bigdata-com/.mcp.json` · `mcpServers`
✗ O conteúdo do repositório é todo Markdown: skills de finanças como valuation, credit, moat e screen, sem código executável de agente — `plugins/bigdata-com/skills/bigdata-valuation/SKILL.md` · `SKILL.md`

### binyamineden/letmewatch — descartar

- Código: 10 arquivos, 14 KB; linguagens: py 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Poderia inspirar apenas uma skill opcional de análise de vídeo (frames + transcrição) usando ffmpeg/whisper externos; não há componente arquitetural aproveitável.
- Já no plano: não (mais próximo: F22.7/RAG multimodal 34.7, que já cobre mídia ligada a conteúdo)

✓ Script Python extrai frames de mudanças de cena usando ffmpeg com filtro select gt(scene,threshold) e analisa o log showinfo para obter timestamps — `skills/letmewatch/video-extract.py` · `extract_scene_frames`
✓ Fallback extrai frames em intervalos regulares quando há menos de 3 mudanças de cena — `skills/letmewatch/video-extract.py` · `extract_interval_frames`
✓ Usa ffprobe para ler duração, resolução e presença de áudio do vídeo — `skills/letmewatch/video-extract.py` · `get_video_info`
✓ Transcreve o áudio com whisper ou mlx_whisper se instalados, extraindo WAV mono 16 kHz antes — `skills/letmewatch/video-extract.py` · `transcribe_audio`
✓ Limita a saída a 40 frames e renomeia os arquivos com timestamps no formato MMmSSs — `skills/letmewatch/video-extract.py` · `format_timestamp`
✓ Versão shell duplica a mesma lógica de extração com ffmpeg, ffprobe e grep de pts_time — `skills/letmewatch/video-extract.sh` · `video-extract.sh`
✓ Saída é texto para consumo pelo modelo (WORK_DIR, TOTAL_FRAMES, BATCHES, TRANSCRIPT, lista de frames) — `skills/letmewatch/video-extract.py` · `main`
✗ Empacotado como plugin do Claude Code com marketplace.json e comandos slash (video, video-dir, video-last) — `.claude-plugin/plugin.json` · `plugin.json`

### brief-hq/brief-plugins — descartar

- Código: 30 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: ISC License  (modelo: ISC License)
- Serve ao zylos: nada
- Já no plano: não

✓ Arvore tem 30 arquivos, todos .md/.json/.png, com zero bytes de codigo em qualquer linguagem — `README.md` · `brief-plugins`
✓ Plugin declarado como pacote Claude com manifesto e ponto de entrada de marketplace, sem implementacao — `plugins/brief/.claude-plugin/plugin.json` · `plugin`
✓ Configuracao MCP apenas declarativa apontando servidores externos, sem servidor proprio — `plugins/brief/.mcp.json` · `mcpServers`
✓ Comandos sao prompts em markdown para o Claude executar, nao codigo — `plugins/brief/commands/ask.md` · `ask`
✓ Licenca ISC em arquivo LICENSE dedicado — `LICENSE` · `ISC`
✗ Skill em markdown puro (SKILL.md), sem logica programavel — `plugins/brief/skills/brief/SKILL.md` · `SKILL`
✗ Evals usam mocks de ferramentas escritos em markdown (respostas fake), nao testes de codigo — `plugins/brief/evals/mocks/brief-plugin/brief_search.md` · `brief_search`
✗ Graders de eval sao criterios em markdown, nao verificadores executaveis — `plugins/brief/evals/find-ticket-context/graders/calls-brief-search.md` · `calls-brief-search`

### cbetz/trove — descartar

- Código: 915 arquivos, 52 KB; linguagens: py 46 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote Python que compara custo de benefício hospitalar entre HCRIS e Form 990 com casamento de períodos por EIN/CCN — `packages/analytics/src/analytics/community_benefit.py` · `community_benefit_gap`
✓ Seleção do relatório de custo mais próximo do período fiscal do 990, com desempate por status de relatório — `packages/analytics/src/analytics/community_benefit.py` · `select_period_matched_reports`
✓ Leitura e filtragem do índice CSV do IRS de retornos eletrônicos por ano — `packages/form990/src/form990/index.py` · `filter_990s_for_tax_year`
✓ Constrói índice de aprovações de novos medicamentos FDA juntando CDER e CBER com enriquecimentos openFDA — `packages/fda_sba/src/fda_sba/__init__.py` · `build_index`
✓ Scraping das páginas de produtos de terapia celular/gênica do FDA com cache local — `packages/fda_sba/src/fda_sba/cber.py` · `parse_cber_product`
✓ Crosswalk CCN<->EIN embutido como parquet com atualização via API do CBI — `packages/crosswalk/src/crosswalk/refresh.py` · `refresh_from_cbi`
✗ Skills em Markdown para Claude (fda-analyst, hcris-analyst), não código executável de agente — `skills/fda-analyst/SKILL.md` · `SKILL.md`
✗ Scripts que geram site estático e bundles web com os dados, sem relação com runtimes de agentes — `scripts/build_web_bundles.py` · `build_web_bundles`

### chikeka/competition-checker — descartar

- Código: 29 arquivos, 10 KB; linguagens: py 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial: o zylos já cobre notificações, monitoramento (zylos-rastreador, 34.6) e integridade por hash (32.9, 35.4) de forma mais robusta; a normalização de texto para hash é trivial de reimplementar.
- Já no plano: 32.9, 35.4, 34.6

✓ Faz fingerprint determinístico SHA-256 de texto normalizado e JSON canônico — `scripts/fingerprint.py` · `fingerprint_sidecar`
✓ Gera PDF estilizado de relatório Markdown via weasyprint — `scripts/generate_pdf.py` · `STYLESHEET`
✓ Envia notificações para stdout, Slack webhook e desktop (osascript/notify-send) — `scripts/notify.py` · `notify_slack`
✓ Comandos do plugin definidos só como documentação Markdown, sem código executável — `commands/watch.md` · `watch`
✓ Instruções de skill em Markdown, não implementação — `skills/competition-checker/SKILL.md` · `SKILL`

### chopratejas/vitals — descartar

- Código: 25 arquivos, 72 KB; linguagens: py 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideia de trilha de proveniência (quem editou o quê por sessão) dialoga vagamente com o rastro/livro de evidências (F14), mas a implementação é Python acoplada a hooks do Claude Code, não reaproveitável como código. A análise de churn/acoplamento não cobre nenhum item pendente do plano.
- Já no plano: não

✓ Analisa complexidade por AST de Python e, para outras linguagens, por profundidade de indentação, com gate que zera arquivos rasos — `scripts/complexity.py` · `compute_complexity`
✓ Guarda eventos de proveniência de edições e resumos de sessão em SQLite com WAL e migração por versão de esquema — `scripts/db.py` · `insert_provenance_event`
✓ Extrai churn por arquivo, acoplamento por co-mudança e truck factor direto do git log via subprocesso — `scripts/git_analysis.py` · `get_co_change_coupling`
✓ Combina complexidade, churn, acoplamento e conhecimento em nota de saúde 1-10 com penalidade por alta proporção de código gerado por IA — `scripts/health_score.py` · `compute_file_health`
✓ Captura eventos de edição via hooks PostToolUse/SessionEnd do Claude Code, lendo JSON do stdin — `scripts/provenance.py` · `capture`
✓ Gera relatório de terminal ANSI com hotspots, tendências entre snapshots, acoplamento e risco de bus factor — `scripts/report.py` · `format_health_report`
✓ CLI que orquestra a análise completa, com modo degradado sem git (só complexidade) — `scripts/vitals_cli.py` · `run_report`

### chrisvoncsefalvay/claude-d3js-skill — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório só tem 7 arquivos, todos documentação/templates, sem bytes de código em nenhuma linguagem — `SKILL.md` · `SKILL.md`
✗ Template de gráfico interativo em JSX, não em Rust, sem integração com agentes — `assets/chart-template.jsx` · `chart-template.jsx`
✗ Outro template JSX para gráficos interativos, material de tutorial de visualização — `assets/interactive-template.jsx` · `interactive-template.jsx`
✗ Dados de exemplo em JSON para os templates de gráfico — `assets/sample-data.json` · `sample-data.json`
✗ Referência de esquemas de cores em Markdown, material didático de D3 — `references/colour-schemes.md` · `colour-schemes.md`
✗ Padrões de D3 em Markdown, sem qualquer mecanismo executável — `references/d3-patterns.md` · `d3-patterns.md`
✗ Referência de escalas D3 em Markdown, sem licença declarada no repositório — `references/scale-reference.md` · `scale-reference.md`

### chrlss11/claude-socratic-plugin — descartar

- Código: 11 arquivos, 8 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: a ideia de glossário de conceitos já explicados e de instruções por sessão é coberta por 37.2/37.12 e F22; o mecanismo em si é um prompt de 8 KB, não infraestrutura.
- Já no plano: 37.2, 37.3, 37.12, F22

✓ Hook de SessionStart que injeta contexto de instrução em JSON na sessão — `hooks-handlers/session-start.py` · `build_context`
✓ Configuração persistida em JSON no diretório home com tipos de explicação habilitáveis — `hooks-handlers/session-start.py` · `DEFAULT_CONFIG`
✓ Glossário de conceitos em Markdown lido por cabeçalhos '## ' para evitar re-explicação — `hooks-handlers/session-start.py` · `load_glossary_terms`
✓ Fluxo de primeira execução que gera contexto de setup antes de responder o usuário — `hooks-handlers/session-start.py` · `build_first_run_context`
✓ Ponto de entrada que emite hookSpecificOutput e sai silenciosamente em erro — `hooks-handlers/session-start.py` · `main`
✓ Comandos do plugin são apenas arquivos Markdown de prompt, sem código — `commands/socratic.md` · `socratic`
✓ Detecção de primeira execução baseada em existência do arquivo de config — `hooks-handlers/session-start.py` · `is_first_run`

### circlebackai/claude-code-plugin — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivo de configuração de servidores MCP externos, não implementa servidor nem cliente MCP próprio — `.mcp.json` · `mcpServers`
✗ Repositório contém apenas manifestos e documentação, sem nenhum arquivo de código-fonte — `README.md` · `README`
✗ Manifesto de plugin do Claude Code, que apenas registra metadados do plugin — `.claude-plugin/plugin.json` · `plugin`

### zoom/videosdk-s3-cloud-recordings — descartar

- Código: 18 arquivos, 11 KB; linguagens: ts 5 arq.; licença detectada: LICENSE.md: Use of this sample app is subject to our [Terms of Use](https://explore.zoom.us/en/video-sdk-terms/). (modelo: Terms of Use do Video SDK da Zoom (sample app, não é licença open source típica))
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express que valida assinatura HMAC-SHA256 do webhook da Zoom e responde ao desafio endpoint.url_validation — `src/server.ts` · `hashForVerify`
✓ Fila em memória (fastq) com concorrência 4 que baixa a gravação e faz upload ao S3, marcada pelo próprio código como não adequada a produção — `src/server.ts` · `fetchQueue`
✓ Upload em stream para bucket S3 via @aws-sdk/lib-storage com progresso em porcentagem — `src/aws-uploader.ts` · `uploadToBucket`
✓ Extração de bucket e região a partir de URI S3 via regex — `src/aws-uploader.ts` · `getS3Url`
✓ Download da gravação como stream autenticado com token Bearer usando got — `src/zoom-downloader.ts` · `downloadCloudRecording`
✓ Mapeia o payload session.recording_completed em itens de fila e remove duplicatas por id — `src/utils.ts` · `mapToQueueItems`
✓ Tipos do domínio: RecordingFile (id, file_size, download_url, MP4/M4A) e corpos de webhook tipados — `src/types.ts` · `RecordingFile`

### zoom/videosdk-web-telehealth — descartar

- Código: 123 arquivos, 15 KB; linguagens: tsx 66 arq., ts 28 arq., js 4 arq., mjs 1 arq., cjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicação web de telemedicina com conexão Postgres via drizzle-orm e pool postgres-js (max 5, idle_timeout 20) — `src/server/db/index.ts` · `drizzle`
✓ Validação de variáveis de ambiente com zod inclui chaves do Zoom SDK/API e armazenamento S3 ou Vercel Blob — `src/env.js` · `createEnv`
✓ Controle de acesso por papel (patient/doctor) no middleware, bloqueando rotas de pacientes — `src/proxy.ts` · `FORBIDDEN_FOR_PATIENT`
✓ Cliente tRPC com superjson e react-query para a interface — `src/app/providers.tsx` · `Providers`
✓ Dashboard com ações por papel e consulta de próximas sessões via tRPC (api.room.getUpcoming) — `src/components/Dashboard.tsx` · `Dashboard`
✓ Páginas marcadas como client-driven forçando render dinâmica (comentário 'ponytail'), sem SSG — `src/app/layout.tsx` · `RootLayout`
✓ Selecionador de grupo sanguíneo simples de formulário, sem processamento de conteúdo ou embeddings — `src/components/BloodGroup.tsx` · `BloodGroupSelect`

### zoom/zoom-cerebras-chatbot-sample — descartar

- Código: 13 arquivos, 5 KB; linguagens: js 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Histórico de conversa é um objeto em memória por JID de usuário, sem persistência, sem embeddings nem busca vetorial — `src/cerebras.js` · `conversationHistory`
✓ Chama a API da Cerebras com streaming SSE e concatena os deltas de conteúdo — `src/cerebras.js` · `callCerebrasAPI`
✓ Envia resposta de volta ao Zoom via API IM de mensagens com robot_jid — `src/sendChatbotMessage.js` · `sendChatToZoom`
✓ Obtém token OAuth do Zoom via client credentials para autenticar o bot — `src/zoomAuth.js` · `getChatbotToken`
✓ Webhook do Zoom trata apenas bot_notification, bot_installed, app_deauthorized e endpoint.url_validation — `src/zoomWebhookHandler.js` · `handleZoomWebhook`
✓ Servidor Express mínimo que expõe um endpoint configurável por variável de ambiente para receber os webhooks — `index.js` · `handleZoomWebhook`

### zoom/zoom-chatbot-claude-sample — descartar

- Código: 11 arquivos, 4 KB; linguagens: js 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com uma rota de webhook que trata eventos bot_notification, bot_installed, app_deauthorized e endpoint.url_validation — `src/zoomWebhookHandler.js` · `handleZoomWebhook`
✓ Chama a API de completions antiga da Anthropic (claude-v1, endpoint /v1/complete) concatenando histórico em um único prompt — `src/anthropic.js` · `callAnthropicAPI`
✓ Histórico de conversa guardado em objeto em memória, chaveado por toJid, sem persistência — `src/anthropic.js` · `conversationHistory`
✓ Envia resposta ao Zoom via API im/chat/messages com robot_jid e mensagem formatada head/body — `src/sendChatbotMessage.js` · `sendChatToZoom`
✓ Obtém token OAuth via client_credentials com Basic Auth do CLIENT_ID/SECRET — `src/zoomAuth.js` · `getChatbotToken`
✓ Resposta ao desafio de validação do webhook devolve apenas plainToken, sem computar o HMAC pedido pelo Zoom — `src/zoomWebhookHandler.js` · `endpoint.url_validation`
✓ Configuração toda por variáveis de ambiente em .env, sem testes, sem licença — `index.js` · `app.listen`

### zoom/zoom-cohere-chatbot-sample — descartar

- Código: 12 arquivos, 4 KB; linguagens: js 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com um único endpoint POST /cohere que despacha eventos de webhook do Zoom — `index.js` · `handleZoomWebhook`
✓ Histórico de conversa mantido em objeto em memória indexado por userJid, sem persistência e sem recuperação semântica — `src/cohere.js` · `conversationHistory`
✓ Chamada direta à API de chat do Cohere (modelo command-r-plus-08-2024) via axios, sem gateway nem roteamento de modelos — `src/cohere.js` · `callCohereAPI`
✓ Envio da resposta de volta ao Team Chat do Zoom via API REST com robot_jid e token de bot — `src/sendChatbotMessage.js` · `sendChatToZoom`
✓ Obtenção de token de chatbot via OAuth client_credentials do Zoom com segredo em variável de ambiente — `src/zoomAuth.js` · `getChatbotToken`
✓ Tratamento mínimo de eventos do webhook (bot_notification, bot_installed, endpoint.url_validation) sem validação criptográfica do payload — `src/zoomWebhookHandler.js` · `handleZoomWebhook`

### acme/deerflow-extension-acme — indisponível

repositório inexistente ou privado

### anthropics/claude-plu — indisponível

repositório inexistente ou privado

### author/plugin — indisponível

repositório inexistente ou privado

### clouddrove/claude-skills — indisponível

repositório inexistente ou privado
