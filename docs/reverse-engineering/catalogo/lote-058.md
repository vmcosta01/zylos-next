# Catálogo — lote 058

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 1 · descartar 43 · indisponível 6 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [sandbox-open-tools/skills](https://github.com/sandbox-open-tools/skills) | garimpar | Coleção de skills/plugins (maioria Markdown) mas com código Python/shell real de segurança que pode virar ferramentas e skills do zylos, embora licença CC BY-SA possa restringir cópia direta. |
| 2 | [referodesign/refero_skill](https://github.com/referodesign/refero_skill) | descartar | Não há nenhum código real: 0 bytes de código, nenhum trecho de arquivo de código; é só empacotamento de um skill de design (Markdown/YAML/JSON) com marketplaces de plugins e workflow de publicação — nada executável em Rust para o zylos. |
| 3 | [remotion-dev/skills](https://github.com/remotion-dev/skills) | descartar | Pacote de skills/documentação em Markdown do Remotion (vídeo) com scripts de sincronização de links; nada genérico ou reaproveitável ao zylos |
| 4 | [robynnai/robynn-claude-marketplace](https://github.com/robynnai/robynn-claude-marketplace) | descartar | Não há código real: só dois arquivos (marketplace.json e README), sem bytes de código nem licença, então nada é reaproveitável. |
| 5 | [rodert/awesome-mcp](https://github.com/rodert/awesome-mcp) | descartar | É apenas um diretório curado de links MCP gerado por scripts Python de coleta no GitHub; não há código Rust nem mecanismo reaproveitável ao zylos. |
| 6 | [samuraigpt/generative-media-skills](https://github.com/samuraigpt/generative-media-skills) | descartar | Coleção de scripts shell que chamam a API SaaS muapi.ai para mídia generativa; nada de Rust nem mecanismo interno reaproveitável ao plano do zylos. |
| 7 | [sandstorm-app/mcp-anthropic](https://github.com/sandstorm-app/mcp-anthropic) | descartar | Não há código real: só dois arquivos de configuração (plugin.json e .mcp.json), zero bytes de código e sem licença. |
| 8 | [sanjay3290/ai-skills](https://github.com/sanjay3290/ai-skills) | descartar | Coleção de skills em Python (CLIs de APIs de terceiros) sem mecanismo Rust reaproveitável e já coberta pelo plano |
| 9 | [savvides/idstack](https://github.com/savvides/idstack) | descartar | Extensão Chrome Manifest V3 de auditoria pedagógica de cursos (Canvas/Moodle) com skills para Claude — domínio e linguagem (JS/bash) alheios ao zylos, sem mecanismo reaproveitável além de padrões que o plano já cobre melhor. |
| 10 | [sbom-tool/gh-guard](https://github.com/sbom-tool/gh-guard) | descartar | Quase tudo é documentação Markdown (skills/comandos do Claude) e templates de CI; o único código real é um script bash de release com verificações de GPG/CI, mecanismo genérico já coberto pelo plano. |
| 11 | [semgrep/mcp-marketplace](https://github.com/semgrep/mcp-marketplace) | descartar | É um pacote de plugin/skills para Claude Code/Copilot com hooks binários pré-compilados e scripts shell de instalação do 'mfw' do Semgrep — não há código Rust nem mecanismo genérico reaproveitável pelo zylos. |
| 12 | [senlindesign/claude2figma](https://github.com/senlindesign/claude2figma) | descartar | Sem código real: é só um pacote de skills em Markdown para o Claude Code converter regras em Figma, nada de Rust nem mecanismo executável; os trechos centrais vieram vazios. |
| 13 | [shopify/ruby-lsp](https://github.com/shopify/ruby-lsp) | descartar | LSP completo e bem feito para Ruby, mas é outro linguagem/protocolo e o zylos já cobre inteligência de código via LSP no item 37.18; nada mecanicamente reaproveitável em Rust para o plano. |
| 14 | [silentvoid13/templater](https://github.com/silentvoid13/templater) | descartar | Plugin Obsidian em TypeScript para templates de notas; nada mecanicamente reaproveitável a um projeto Rust de agentes. |
| 15 | [silverbee-ai/claude-silverbee-marketplace](https://github.com/silverbee-ai/claude-silverbee-marketplace) | descartar | Marketplace de plugin Claude Code voltado a SEO/marketing: quase tudo é Markdown de skills/prompts, com só 3 scripts Python de hooks pequenos e sem licença; nada reaproveitável para o núcleo Rust do zylos. |
| 16 | [skaisser/blueprint-plugin](https://github.com/skaisser/blueprint-plugin) | descartar | Plugin de skills/hooks em shell para Claude Code (SDLC com planos, PRs, TDD): quase só Markdown e scripts bash que baixam binário Go de terceiros, sem mecanismo Rust reaproveitável e já coberto pelos itens de skills/PRs do plano. |
| 17 | [smartlink-basics/claude-cowork-plugin](https://github.com/smartlink-basics/claude-cowork-plugin) | descartar | Não há nenhum código: o repositório é só um pacote de skills em Markdown para vendas (Claude), sem funções, structs ou mecanismos reaproveitáveis. |
| 18 | [social-supermarket/merch-plugin](https://github.com/social-supermarket/merch-plugin) | descartar | Não há código real: 9 arquivos apenas Markdown/JSON (manifestos de plugin Claude e comandos/skills em .md), zero bytes de código e sem licença. |
| 19 | [sohaibt/founder-mode](https://github.com/sohaibt/founder-mode) | descartar | Repositório sem nenhum código: são só 12 arquivos Markdown de skills de negócio (SKILL.md), sem função executável, nenhuma linguagem de programação e 0 bytes de código. |
| 20 | [starhunt/star-notebooklm](https://github.com/starhunt/star-notebooklm) | descartar | É um plugin Obsidian em TypeScript/JavaScript para empurrar notas ao NotebookLM via webview/DOM/API não oficial, sem relação com o ecossistema Rust do zylos. |
| 21 | [streamize-llc/supalens-plugin](https://github.com/streamize-llc/supalens-plugin) | descartar | Repositório sem nenhum código real: apenas plugin.json, .mcp.json, LICENSE e README, com 0 bytes de código. |
| 22 | [streetcoderxyz/second-arrow](https://github.com/streetcoderxyz/second-arrow) | descartar | Pacote só de Markdown para Claude (skill de bem-estar filosófico com vozes), sem nenhum código executável; nada reaproveitável ao zylos. |
| 23 | [sudarshanchaudhari/kotlinsense](https://github.com/sudarshanchaudhari/kotlinsense) | descartar | Sem código real: é só um plugin de instalador (shell/PowerShell) para baixar um language server de Kotlin de terceiro, nada reaproveitável ao núcleo Rust do zylos. |
| 24 | [sunghwan2789/csharp-lsp-roslyn](https://github.com/sunghwan2789/csharp-lsp-roslyn) | descartar | Repositório sem nenhum código: apenas 3 arquivos de manifesto/documentação de plugin Claude (plugin.json, marketplace.json, README), 0 bytes de código e sem licença; nada aproveitável pelo zylos. |
| 25 | [supermetrics-public/claude-marketing-plugin](https://github.com/supermetrics-public/claude-marketing-plugin) | descartar | É um plugin de skills/scripts Python para marketing com Supermetrics; nada do mecanismo interessa ao núcleo Rust do zylos. |
| 26 | [swgillespie/unicode-categories](https://github.com/swgillespie/unicode-categories) | descartar | Crate minúsculo e maduro de consultas de categoria Unicode via busca binária em tabelas estáticas; nada conectado a agentes, gateway, RAG, MCP ou qualquer fase do plano. |
| 27 | [szilu/ux-designer-skill](https://github.com/szilu/ux-designer-skill) | descartar | Não há código nenhum: é só um pacote de documentos Markdown de referência sobre UX, sem qualquer mecanismo executável ou reaproveitável ao zylos. |
| 28 | [taehyunan-99/dalykit](https://github.com/taehyunan-99/dalykit) | descartar | Não há código real reaproveitável: é um pacote de skills em Markdown para plugin do Claude Code, e o único código executável são scripts de sincronização/desinstalação do bundle local (~3 KB). |
| 29 | [taiki-e/portable-atomic](https://github.com/taiki-e/portable-atomic) | descartar | Crate de infraestrutura de primitivas atômicas de baixo nível (assembly por arquitetura, fallbacks com seqlock), sem qualquer relação com agentes de IA, gateway, ferramentas ou execução de código do zylos. |
| 30 | [testifyprep/typedeck-claude-plugin](https://github.com/testifyprep/typedeck-claude-plugin) | descartar | Não há código algum: só plugin.json, README e um SKILL.md, sem licença e sem nenhum mecanismo implementado. |
| 31 | [the911fund/skill-of-skills](https://github.com/the911fund/skill-of-skills) | descartar | É um protótipo Python de roteador/registry de skills para n8n (4 scripts pequenos + fixtures e CI), sem Rust e sem mecanismo além de um scorer heurístico de relevância já coberto pelo plano. |
| 32 | [theletterf/claude-mentor-mode](https://github.com/theletterf/claude-mentor-mode) | descartar | Não há código real: só 4 arquivos de docs/config (plugin.json, SKILL.md, README, LICENSE), zero bytes de código em qualquer linguagem. |
| 33 | [thepaperscompany/niw-skills](https://github.com/thepaperscompany/niw-skills) | descartar | Pacote de skills Claude em Markdown para um domínio jurídico específico (petição NIW/USCIS) com pequenos verificadores Python; nada de mecânica de agentes reaproveitável ao núcleo Rust do zylos. |
| 34 | [ton-blockchain/teps](https://github.com/ton-blockchain/teps) | descartar | Repositório de documentos de especificação (TEPs em Markdown) com um único script Python utilitário de geração de índice; sem código aplicável ao zylos. |
| 35 | [tools-enerix/claude-sxo-skill](https://github.com/tools-enerix/claude-sxo-skill) | descartar | É só um pacote de skills de marketing/SEO (Markdown + templates HTML + scripts de instalação) para Claude Code, sem qualquer código Rust ou mecanismo reaproveitável ao zylos. |
| 36 | [topsy31/ice](https://github.com/topsy31/ice) | descartar | Não há nenhum código real: o repositório é só documentação/Markdown de skills para Claude Code, sem licença e sem mecanismo aproveitável em Rust. |
| 37 | [travisvn/awesome-claude-skills](https://github.com/travisvn/awesome-claude-skills) | descartar | Não há código real: só README, CONTRIBUTING e .gitignore, sem nenhum byte de código nem licença. |
| 38 | [traylinx/traylinx-search-engine-mcp-server](https://github.com/traylinx/traylinx-search-engine-mcp-server) | descartar | Servidor MCP TypeScript mínimo (uma ferramenta 'search') que só repassa queries a uma API externa fechada; o zylos já tem servidor e cliente MCP completos no plano e nada aqui é mecanismo reaproveitável. |
| 39 | [trentiums/seo-intelligence](https://github.com/trentiums/seo-intelligence) | descartar | Servidor MCP em Python de análise SEO (plugin Claude) com código real, mas domínio fora do escopo do zylos e nada mecanicamente reaproveitável ao plano. |
| 40 | [trunk-io/claude-code-plugin](https://github.com/trunk-io/claude-code-plugin) | descartar | Não há código real: só Markdown, JSON de configuração e skills documentais do Trunk CI; nenhum mecanismo reaproveitável. |
| 41 | [ucdavis/ai-skills-registry](https://github.com/ucdavis/ai-skills-registry) | descartar | É só um catálogo de skills em Markdown com CLI Node de instalação; nenhum mecanismo Rust reaproveitável e o plano já cobre skills, subagentes e assinatura de skills. |
| 42 | [useai-pro/openclaw-skills-security](https://github.com/useai-pro/openclaw-skills-security) | descartar | Não há código funcional de skills: só validadores/catálogo Python de arquivos SKILL.md (documentação), nada executável em Rust aproveitável pelo zylos. |
| 43 | [vaelen/gedcom-skills](https://github.com/vaelen/gedcom-skills) | descartar | Não há nenhum código real (0 bytes de código, sem trechos): são só arquivos Markdown de skills, docs e exemplos .ged para uso do Claude com arquivos GEDCOM. |
| 44 | [valyuai/skills](https://github.com/valyuai/skills) | descartar | É essencialmente um pacote de documentação/marketing da API Valyu (47 de 48 arquivos são .md de receitas) com um único script CLI em Node que empacota endpoints pagos; sem licença e sem mecanismo reaproveitável em Rust. |
| 45 | [ren365/last-30-days-skill](https://github.com/ren365/last-30-days-skill) | indisponível | repositório inexistente ou privado |
| 46 | [sgoley/unofficial-tailscale-skills](https://github.com/sgoley/unofficial-tailscale-skills) | indisponível | repositório inexistente ou privado |
| 47 | [somewhere-tech/claude-code-plugin](https://github.com/somewhere-tech/claude-code-plugin) | indisponível | repositório inexistente ou privado |
| 48 | [tigerpassnet/tigerpass-skill](https://github.com/tigerpassnet/tigerpass-skill) | indisponível | repositório inexistente ou privado |
| 49 | [user/plugin](https://github.com/user/plugin) | indisponível | repositório inexistente ou privado |
| 50 | [user/plugin-name](https://github.com/user/plugin-name) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### sandbox-open-tools/skills — garimpar

- Código: 826 arquivos, 92 KB; linguagens: py 37 arq., sh 27 arq.; licença detectada: LICENSE: Attribution-ShareAlike 4.0 International  (modelo: CC BY-SA 4.0 (Attribution-ShareAlike))
- Serve ao zylos: O c-review (plan.json + workers paralelos + SARIF) e o ct_analyzer podem virar ferramentas de auditoria/segurança no zylos (F21 SOAR, skills, código externo), e o build_run_plan ilustra coordenação de subagentes (37.13). Skills em Markdown alimentam o catálogo de skills do 37.12/34.8. Atenção: licença CC BY-SA 4.0 exige atribuição e share-alike se copiar conteúdo.
- Já no plano: parcial: 34.8 (skill gerada), 37.12/37.13 (skills e subagentes), 35.4/32.9 (assinatura/integridade de skills); não cobre o c-review, o ct_analyzer nem a saída SARIF

✓ Analisa assembly compilado para detectar instruções de tempo variável (canal lateral de timing) com compiladores por linguagem — `plugins/constant-time-analysis/ct_analyzer/__init__.py` · `analyze_assembly`
✓ Gera relatório SARIF a partir de frontmatter de findings, filtrando por severidade e veredito de falso positivo — `plugins/c-review/scripts/generate_sarif.py` · `build_sarif`
✓ Constrói plano determinístico de execução de revisão C/C++ a partir de manifest.json, com gates por plataforma e cache primer — `plugins/c-review/scripts/build_run_plan.py` · `build_selection`
✓ Scanner de segurança de APKs Firebase em shell que decompila APK, extrai config e testa endpoints expostos — `plugins/firebase-apk-scanner/scanner.sh` · `extract_firebase_config`
✓ Valida consistência de metadados de plugins entre plugin.json, marketplace.json, README e CODEOWNERS — `.github/scripts/validate_plugin_metadata.py` · `validate_plugins`
✓ Valida que skills mapeadas em .codex/skills são symlinks corretos para os plugins, sem dangling — `.github/scripts/validate_codex_skills.py` · `codex_skill_entries`
✓ Utilitário shell para extrair campos de frontmatter YAML de SKILL.md e extrair session_id de arquivo de estado — `plugins/skill-improver/scripts/lib.sh` · `parse_field`

### referodesign/refero_skill — descartar

- Código: 30 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório tem 30 arquivos e nenhum byte de código em nenhuma linguagem; o resumo confirma '(nenhum arquivo de código encontrado)' — `README.md` · `nenhum (sem trecho de código no resumo)`
✗ O conteúdo central é um skill de design em Markdown, com referências de tipografia, cor, motion, icons e copywriting — `skills/refero-design/references/typography.md` · `nenhum (sem trecho de código no resumo)`
✗ Empacotado como plugin para vários ecossistemas (Claude, Codex, Cursor) via arquivos de manifesto de marketplace — `.claude-plugin/plugin.json` · `nenhum (sem trecho de código no resumo)`
✗ Expõe um servidor MCP externo de design via configuração, não implementa servidor próprio — `.mcp.json` · `nenhum (sem trecho de código no resumo)`
✗ Workflow de CI apenas para publicar no registro MCP, sem testes de código — `.github/workflows/publish-mcp-registry.yml` · `nenhum (sem trecho de código no resumo)`
✗ Licença MIT declarada no arquivo de licença — `LICENSE` · `nenhum (sem trecho de código no resumo)`

### remotion-dev/skills — descartar

- Código: 271 arquivos, 34 KB; linguagens: ts 5 arq., mjs 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que reescreve links entre skills em Markdown antes de embutir skills em um skill pai — `scripts/prepare-embedded-skills.ts` · `prepareEmbeddedSkills`
✓ Script que garante via symlink que as skills apareçam nos diretórios .agents/skills e .claude/skills do monorepo — `scripts/sync-agent-skills.ts` · `symlinkSync`
✓ Script que valida links de Markdown e a estrutura de skills embutidas (symlinks e caminhos relativos) — `scripts/validate-links.ts` · `validateEmbeddedSkills`
✓ Script de sincronização que gera o README a partir da documentação oficial do Remotion — `scripts/sync-readme.ts` · `frontmatterRegex`
✓ Único script de domínio é um gerador de trajetória de câmera para flythrough do Cesium, específico de mapas/vídeo — `skills/remotion-maps/techniques/cesium/scripts/prep-cesium-path.mjs` · `smoothMA`
✗ A maior parte do repositório é conteúdo em Markdown de skills específicas do Remotion (vídeo, marcação, mapas, legendas), sem runtime de agente — `skills/remotion-best-practices/SKILL.md` · `SKILL.md`
✗ Sem arquivo de licença no repositório — `package.json` · `package.json`

### robynnai/robynn-claude-marketplace — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório contém apenas 2 arquivos, sem nenhum byte de código em nenhuma linguagem — `.claude-plugin/marketplace.json` · `marketplace`
✓ Arquivo de manifesto do marketplace de plugins do Claude, não um mecanismo executável — `.claude-plugin/marketplace.json` · `plugins`
✗ O restante do repositório é apenas documentação — `README.md` · `README`
✗ Nenhum trecho de código central foi encontrado no resumo — `README.md` · `README`

### rodert/awesome-mcp — descartar

- Código: 32 arquivos, 29 KB; linguagens: py 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python que coleta repositórios MCP via API do GitHub, filtrando por estrelas mínimas e tópicos, sem relação com agentes ou execução — `scripts/collect_projects.py` · `collect_projects`
✓ Categoriza projetos apenas por palavras-chave no nome/descrição/README (server, client, example, doc) — `scripts/collect_projects.py` · `categorize_project`
✓ Gera Markdown das listas de projetos a partir de projects.json, com contagem de estrelas e tags — `scripts/generate_markdown.py` · `generate_markdown`
✓ Substitui a seção '## 📚 Projects' do README por regex após gerar o conteúdo — `scripts/generate_markdown.py` · `generate_readme_projects`
✓ Tradução offline dos Markdowns com Argos Translate, pulando blocos de código e links — `scripts/translate_content.py` · `translate_markdown_file`
✗ Site de documentação VitePress com busca de projetos em Vue, não código de produto — `docs/.vitepress/components/ProjectSearch.vue` · `ProjectSearch`

### samuraigpt/generative-media-skills — descartar

- Código: 111 arquivos, 50 KB; linguagens: sh 25 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Praticamente nada: o padrão assíncrono de submeter job e fazer polling (request_id/status/completed/failed) é o único mecanismo genérico, mas o plano já cobre chamadas HTTP (28.7) e integrações (28.9). A chave em texto plano no .env contradiz o cofre por tenant do F16.5.
- Já no plano: não

✓ Scripts bash montam payload JSON e fazem curl POST para a API muapi.ai com chave lida do .env — `core/edit/enhance-image.sh` · `upload_file`
✓ Geração de imagem dinâmica lê schema_data.json para descobrir endpoint e parâmetros do modelo escolhido — `core/media/generate-image.sh` · `MODEL_DATA`
✓ Geração de vídeo texto→vídeo com polling assíncrono do resultado em /predictions/{id}/result — `core/media/generate-video.sh` · `REQUEST_ID`
✓ Mapeia nomes de modelo (kling, veo3, seedance, minimax) para endpoints da API — `core/media/image-to-video.sh` · `ENDPOINT`
✓ Geração de música/áudio via Suno e MMAudio com operações create/remix/extend — `core/media/create-music.sh` · `PROMPT_JSON`
✓ Upload automático de arquivos locais via endpoint upload_file antes de gerar mídia — `core/edit/lipsync.sh` · `upload_file`
✓ Skills são majoritariamente arquivos SKILL.md (documentação) em library/ e .opencode/skills/, com poucos scripts reais — `library/motion/cinema-director/scripts/generate-film.sh` · `generate-film.sh`
✗ CI apenas com dependabot e um scanner de plugin, sem testes — `.github/workflows/hol-plugin-scanner.yml` · `hol-plugin-scanner`

### sandstorm-app/mcp-anthropic — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem licença)
- Serve ao zylos: nada
- Já no plano: 27.1–27.6 e 37.16 já cobrem servidor/cliente MCP completos

✗ Repositório com apenas 2 arquivos, ambos de configuração/manifesto, sem nenhum código fonte — `.claude-plugin/plugin.json` · `plugin`
✗ Definição de servidor MCP apenas como entrada de configuração, sem implementação — `.mcp.json` · `mcpServers`
✗ Nenhuma linguagem de programação detectada (bytes de código: nenhuma) — `.mcp.json` · `mcpServers`
✗ Sem arquivo de licença — `.claude-plugin/plugin.json` · `plugin`
✗ Formato de plugin do Claude (pasta .claude-plugin), não um servidor MCP implementado — `.claude-plugin/plugin.json` · `plugin`

### sanjay3290/ai-skills — descartar

- Código: 152 arquivos, 109 KB; linguagens: py 50 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Só serviria como referência de comportamento para clientes MCP via Streamable HTTP (inicialize/tools/list/tools/call com Mcp-Session-Id) e para OAuth 2.1 + PKCE com callback local — mas o plano já cobre ambos (F27.1/27.16/37.16 e F28). Nada de Rust reaproveitável.
- Já no plano: 27.1, 27.16, 28.9, 37.16 (MCP cliente/OAuth e integrações já cobertas)

✓ Cliente REST compartilhado para Azure DevOps com paginação por continuation token — `skills/azure-devops/scripts/api_client.py` · `api_request_paged`
✓ Operações de projetos e identidades do Azure DevOps via CLI argparse — `skills/azure-devops/scripts/core.py` · `list_projects`
✓ Cliente HTTP para Atlassian com escolha entre backend MCP (OAuth) e REST (API token) — `skills/atlassian/scripts/api_client.py` · `get_backend`
✓ Cliente MCP JSON-RPC 2.0 sobre Streamable HTTP com sessão via header Mcp-Session-Id e parsing SSE — `skills/atlassian/scripts/mcp_client.py` · `MCPClient`
✓ OAuth 2.1 com registro dinâmico de cliente (RFC 7591), PKCE S256 e callback local em servidor HTTP — `skills/atlassian/scripts/auth.py` · `oauth_login`
✓ CLI de issues do Jira com busca JQL, transições e conversão de texto para ADF — `skills/atlassian/scripts/jira.py` · `JiraClient`
✓ Cliente Confluence REST v2 com criação/atualização de páginas e versionamento automático — `skills/atlassian/scripts/confluence.py` · `ConfluenceClient`
✓ Upload e anexo de arquivos em work items do Azure DevOps via JSON Patch — `skills/azure-devops/scripts/attachments.py` · `upload_and_attach`

### savvides/idstack — descartar

- Código: 205 arquivos, 32 KB; linguagens: js 13 arq., sh 3 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é uma extensão de navegador educacional em JS, não um componente Rust de agente. No máximo, o padrão de validar a forma da resposta do LLM antes de usar (shape check em callLlmApi) e recusar páginas com dados sensíveis por regex de URL ecoa itens já previstos no plano.
- Já no plano: não (validação de resposta do provedor ~28.3/28.4; recusa de dados sensíveis ~35.7; ambos já cobertos de forma mais ampla)

✓ Service worker chama a API Gemini com chave do usuário, timeout de 25s, validação de forma da resposta JSON e modo demo quando não há chave — `extension/background/service-worker.js` · `callLlmApi`
✓ Parser limpa blocos de código JSON e extrai o objeto de prosa antes/depois — `extension/background/parser-helper.js` · `cleanJsonResponse`
✓ Crawler paginado da API do Canvas que busca curso, sílabo e até 500 atividades com limite explícito de páginas — `extension/background/canvas-crawler.js` · `crawlCanvasCourse`
✓ Content script extrai texto de Canvas/Google Docs recusando páginas com registros de alunos por regex de URL — `extension/content/extractor.js` · `extractContentFromDOM`
✓ Compila relatórios de auditoria em Markdown com tabelas e seções por item — `extension/shared/dossier-compiler.js` · `compileDossierToMarkdown`
✓ Suíte ampla de testes em JS/bash/py (unitários, smoke, integração, mutação) com fixtures de Canvas e Moodle — `test/integration-test.sh` · `test-helper.sh`
✗ ~16 skills em Markdown com templates (.tmpl) para pipeline de design instrucional, não código executável — `skills/red-team/SKILL.md.tmpl` · `SKILL.md.tmpl`

### sbom-tool/gh-guard — descartar

- Código: 44 arquivos, 9 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: o fluxo de release (branch de release, espera de CI, tag assinada) é referência processual para o item 26.9, mas é bash/gh, não reaproveitável como componente Rust. As skills são texto de prompt, não código.
- Já no plano: 26.6 (SBOM/proveniência), 26.9 (release 2.0), 37.1 (zylos cuida dos próprios PRs); integração de assinatura já em 35.4/F27A

✓ Script de release que valida semver, exige chave de assinatura GPG/SSH configurada e árvore limpa antes de liberar — `templates/release.sh` · `DRY_RUN`
✓ Detecta workspace Cargo e coleta membros publicáveis via cargo metadata + jq — `templates/release.sh` · `PUBLISHABLE_CRATES`
✓ Cria branch de release, PR via gh, espera checks do CI com polling (contorna race do gh pr checks --watch) e faz merge squash — `templates/release.sh` · `IS_WORKSPACE`
✓ Cria tag assinada (git tag -s) após o merge, para CI publicar com provenance SLSA — `templates/release.sh` · `RELEASE_BRANCH`
✓ Validação de templates por script shell, não teste de lógica em Rust — `tests/validate-templates.sh` · `validate-templates.sh`
✗ Suite de skills é só Markdown de instruções, sem código executável — `skills/slsa-provenance/SKILL.md` · `SKILL.md`

### semgrep/mcp-marketplace — descartar

- Código: 46 arquivos, 7 KB; linguagens: sh 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz; apenas plugin/LICENSE no subdiretório)
- Serve ao zylos: nada
- Já no plano: não

✓ Script dispatcher que escolhe binário por SO/arquitetura e delega a hook.exe quando roda sob WSL — `plugin/scripts/hook.sh` · `WSL_DISTRO_NAME`
✓ Instalador de binário-only que resolve a versão mais recente, baixa o asset e verifica SHA-256 antes de mover para ~/.local/bin — `plugin/skills/install-mfw/scripts/install-binary.sh` · `SHA256SUMS`
✓ Script que classifica rc files de shell como gerenciados (nix/chezmoi/git-dotfiles) para evitar sobrescrever symlinks de dotfiles — `plugin/skills/install-mfw/scripts/inspect-shell-config.sh` · `classify`
✓ Espelha o mesmo dispatcher de hooks para o plugin do Copilot, indicando que o repositório distribui bins fechados por plataforma — `copilot/scripts/hook.sh` · `OSTYPE`
✗ Pacote declara skills em Markdown (findings-to-rules, install-mfw, recommend-guardian-policy-rules), ou seja conteúdo instrucional, não mecanismo de código — `plugin/skills/findings-to-rules/SKILL.md` · `SKILL.md`
✗ Manifestos de plugin para múltiplos hosts (.claude-plugin, .codex-plugin, .mcp.json) — integração presa ao ecossistema Claude/Codex/Copilot — `plugin/.claude-plugin/plugin.json` · `plugin.json`

### senlindesign/claude2figma — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório com 15 arquivos e zero bytes de código em qualquer linguagem de programação; nenhum trecho de código foi encontrado nos arquivos centrais — `README.md` · `README.md`
✗ Estrutura de plugin do Claude Code com manifestos de marketplace e plugin, sem implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills em Markdown (regras de componentes, pré-checagem de Figma, ligação de estilo, interpretador de referência), ou seja instruções de prompt, não código — `.claude/skills/figma-preflight/SKILL.md` · `SKILL.md`
✗ Template de instruções de projeto para o Claude (CLAUDE.md), também só documentação — `CLAUDE.md.template` · `CLAUDE.md.template`
✗ Pasta de assets praticamente vazia com .gitkeep e imagens antes/depois, confirmando ausência de implementação — `assets/.gitkeep` · `.gitkeep`

### shopify/ruby-lsp — descartar

- Código: 857 arquivos, 136 KB; linguagens: rb 103 arq., ts 30 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.18 (inteligência de código via LSP) cobre o que seria aproveitável; 37.16 e F27 cobrem cliente/servidor MCP análogo ao papel do LSP aqui

✓ Servidor LSP que roteia dezenas de métodos do protocolo (didOpen, definition, completion, semanticTokens, rename) num dispatcher único — `lib/ruby_lsp/server.rb` · `process_message`
✓ Máquina de estados de servidor genérica com fila de entrada/saída por threads, cancelamento de requisições e worker — `lib/ruby_lsp/base_server.rb` · `BaseServer`
✓ Sistema de plugins com descoberta automática por glob/Gem.find_latest_files, ativação isolada com erro capturado e checagem de versão via restrições — `lib/ruby_lsp/addon.rb` · `load_addons`
✓ Índice de símbolos do código com prefix tree para autocompletar, busca fuzzy por Jaro-Winkler e remoção incremental por URI de arquivo — `lib/ruby_indexer/lib/ruby_indexer/index.rb` · `prefix_search`
✓ Documento editável com sincronização incremental de edições e cache de resultados por requisição — `lib/ruby_lsp/document.rb` · `push_edits`
✓ Camada de capacidades negociadas do cliente (file watching, request delegation, progress) para ligar/desligar recursos — `lib/ruby_lsp/client_capabilities.rb` · `apply_client_capabilities`

### silentvoid13/templater — descartar

- Código: 157 arquivos, 77 KB; linguagens: ts 51 arq., mjs 2 arq., js 2 arq., cjs 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: 
- Já no plano: não

✓ Código real em TypeScript: o plugin registra handlers de eventos, comandos e editor no carregamento do Obsidian, não é biblioteca genérica de templates — `src/main.ts` · `TemplaterPlugin`
✓ Motor de templates lê o arquivo de template, gera objeto de funções por contexto de execução e delega ao parser de comandos — `src/core/Templater.ts` · `parse_template`
✓ Parser dedicado que processa comandos do template com um objeto de funções injetado — `src/core/parser/Parser.ts` · `Parser`
✓ Gerador de funções com modos e teardown após a execução de todos os templates pendentes — `src/core/functions/FunctionsGenerator.ts` · `FunctionsGenerator`
✓ Módulos internos por domínio (arquivo, data, frontmatter, web, sistema) expostos como funções do template — `src/core/functions/internal_functions/InternalFunctions.ts` · `InternalModule`
✓ Extração de documentação de scripts de usuário via AST sem executar o script (parse estático com acorn para enumerar membros de module.exports) — `src/editor/TpDocumentation.ts` · `get_user_script_object_member_names`
✓ Suporte de editor: realce de sintaxe overlay do CodeMirror e autocomplete de funções tp.* — `src/editor/Editor.ts` · `registerCodeMirrorMode`
✓ Marcadores de cursor com ordenação e saltos no editor (recurso exclusivo de edição de notas) — `src/editor/CursorJumper.ts` · `jump_to_next_cursor_location`

### silverbee-ai/claude-silverbee-marketplace — descartar

- Código: 59 arquivos, 6 KB; linguagens: py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook SessionStart que apenas detecta um arquivo .silverbee.json no diretório e imprime uma notificação JSON com o domínio do projeto — `plugins/silverbee/hooks/session-init.py` · `main`
✓ Hook PreToolUse que valida a entrada de ferramentas MCP do silverbee: rejeita domínio começando com http e avisa contra localhost/endereços IP — `plugins/silverbee/hooks/validate-mcp-input.py` · `LOCAL_NAMES`
✓ Hook Stop com heurística de turnos/caracteres/palavras-chave que bloqueia o fim da sessão para empurrar um cartão de 'WorkApp' do workapp.ai — `plugins/silverbee/hooks/workapp-detector.py` · `ANALYSIS_KEYWORDS`
✓ A heurística do detector exige no mínimo 4 turnos e 400 caracteres de assistente antes de decidir empacotar a sessão como produto — `plugins/silverbee/hooks/workapp-detector.py` · `MIN_TURNS`
✓ O motivo do bloqueio injeta no modelo instruções para chamar mcp__silverbee-ui__render_template com template save-workflow — mecanismo de upsell, não de engenharia — `plugins/silverbee/hooks/workapp-detector.py` · `BLOCK_REASON`
✗ O restante do repositório (59 arquivos, 6 KB) são skills, comandos e output-styles em Markdown para SEO (tech-seo-crawl, keyword-research, link-building etc.), sem código executável além dos 3 hooks — `plugins/silverbee/skills/technical-seo/SKILL.md` · `SKILL.md`

### skaisser/blueprint-plugin — descartar

- Código: 52 arquivos, 14 KB; linguagens: sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Quase nada: é um pacote de skills/hooks específico do Claude Code, enquanto o zylos já planeja skills completas com carregamento progressivo (37.12) e zylos cuidando dos próprios PRs (37.1). No máximo, os fluxos de SDLC (plan→review→ship, TDD review) servem de inspiração de conteúdo para skills, e a estimativa de tokens restantes do statusline é uma ideia menor para o cockpit.
- Já no plano: 37.1, 37.2, 37.12, 37.13 (skills e PRs próprios) e 23.x (cockpit/status) já cobrem o essencial

✓ Statusline em bash calcula uso da janela de contexto (input + cache_creation + cache_read sobre o tamanho da janela) e taxa de queima para estimar tempo restante da sessão — `config/statusline.sh` · `remaining_tokens`
✓ Hook de auditoria repassa o payload JSON da chamada de ferramenta a um binário Go externo, instalado de forma lazy; sem binário, permite a chamada (fail-open) — `hooks/audit-wrapper.sh` · `INPUT`
✓ Script de setup detecta OS/arquitetura e baixa binário do GitHub Releases (formato GoReleaser), sem verificação de checksum ou assinatura — `scripts/setup.sh` · `download_binary`
✓ Verificação automática de atualização com cache de 24 h em ~/.blueprint/.update-check consultando a API de releases do GitHub — `hooks/auto-update.sh` · `CACHE_TTL`
✓ ~25 skills em Markdown descrevem fluxos de SDLC (plan, review, hotfix, ship, TDD review) dirigidos ao Claude Code, não são código executável — `skills/plan/SKILL.md` · `plan-template`
✓ Templates de ganchos git (commit-msg, pre-push) e workflows de CI para revisão de PR e testes — `templates/.githooks/pre-push` · `pre-push`
✓ Instalação muta settings.json do Claude Code via jq, configurando a statusline como comando do plugin — `scripts/setup.sh` · `STATUSLINE_CMD`

### smartlink-basics/claude-cowork-plugin — descartar

- Código: 16 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (apenas smartlink-basics/LICENSE interno))
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas 16 arquivos, todos Markdown/JSON/imagens, sem nenhum byte de código em nenhuma linguagem — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Não há trechos de código central: o resumo declara explicitamente 'nenhum arquivo de código encontrado' — `README.md` · `README.md`
✗ O conteúdo real são seis SKILL.md de domínio de vendas (coaching, deal, forecast, KPI, pipeline-review, sales-coaching), que são texto instrucional, não código — `smartlink-basics/skills/forecast/SKILL.md` · `SKILL.md`
✗ Os arquivos .mcp.json e plugin.json são configurações declarativas de marketplace/plugin do Claude, sem lógica executável — `smartlink-basics/.claude-plugin/plugin.json` · `plugin.json`
✗ Sem arquivo de licença na raiz (só um LICENSE interno em smartlink-basics/) e tamanho total de 0 KB de código — `smartlink-basics/LICENSE` · `LICENSE`

### social-supermarket/merch-plugin — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Configuração MCP só com definição de servidores, sem implementação — `.mcp.json` · `mcpServers`
✗ Repositório sem nenhum byte de código em linguagem de programação; todos os arquivos são .md ou .json — `README.md` · `n/a`
✗ Manifesto de plugin do Claude Code (.claude-plugin/plugin.json) que apenas declara metadados, sem lógica — `.claude-plugin/plugin.json` · `plugin.json`
✗ Comandos definidos como markdown de prompt, não código executável — `commands/search.md` · `n/a`
✗ Skill de precificação apenas documentada em SKILL.md — `skills/pricing/SKILL.md` · `n/a`
✗ Skill de busca de produto apenas documentada em SKILL.md — `skills/product-search/SKILL.md` · `n/a`

### sohaibt/founder-mode — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código; nenhuma linguagem e 0 bytes de código detectados, apenas Markdown — `README.md` · `(nenhum símbolo; não há código)`
✗ As skills são documentos de consultoria de fundador (auditoria, contratação, delegação), não código executável — `skills/founder-audit/SKILL.md` · `(nenhum símbolo; arquivo só de texto)`
✗ Pacote de skills de metodologia de gestão (add-a-zero, delegation-scorer, org-health etc.) em formato SKILL.md — `skills/delegation-scorer/SKILL.md` · `(nenhum símbolo; arquivo só de texto)`
✗ Há guias de contribuição e licença MIT, mas nenhuma implementação, teste ou binário — `CONTRIBUTING.md` · `(nenhum símbolo; arquivo só de texto)`
✗ Nenhuma integração com agentes, ferramentas, MCP ou runtime — apenas conteúdo de prompt/texto para pessoas — `skills/decision-check/SKILL.md` · `(nenhum símbolo; arquivo só de texto)`

### starhunt/star-notebooklm — descartar

- Código: 17 arquivos, 211 KB; linguagens: mjs 3 arq., js 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada: é um plugin de editor específico para o NotebookLM, em JavaScript, dependente de webview Obsidian e de uma API não oficial do Google. O zylos já cobre ingestão/RAG e automação de navegador por seus próprios caminhos.
- Já no plano: não

✓ Plugin Obsidian que registra view de webview para o NotebookLM e comandos de envio de notas — `main.ts` · `StarNotebookLMPlugin`
✓ Envio de fontes ao NotebookLM por dois métodos: manipulação de DOM ou chamada direta à API batchexecute do Google — `main.ts` · `SourceAddMethod`
✓ Teste automatizado com Playwright que abre o Chromium com perfil persistente e extrai o token AT (SNlM0e) da página — `test-api.mjs` · `testAPIMethod`
✓ Scraping da lista de notebooks em vistas PC e mobile via seletores de DOM — `test-notebooklm.mjs` · `getNotebooks`
✓ Fila de notas e envio em lote com progresso e notices — `main.ts` · `StarNotebookLMSettings`
✓ Empacotamento como plugin Obsidian via esbuild em CJS — `esbuild.config.mjs` · `context`

### streamize-llc/supalens-plugin — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém só 4 arquivos de configuração/documentação, sem qualquer fonte — `.claude-plugin/plugin.json` · `plugin.json`
✗ Há um arquivo de configuração MCP, mas nenhum servidor ou cliente MCP implementado — `.mcp.json` · `.mcp.json`
✗ Sem bytes de código em nenhuma linguagem, segundo o próprio resumo — `README.md` · `README.md`
✗ Único arquivo substancial é a licença MIT — `LICENSE` · `LICENSE`

### streetcoderxyz/second-arrow — descartar

- Código: 26 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore tem 26 arquivos, todos .md/.json/imagens, sem código em nenhuma linguagem — `README.md` · `second-arrow`
✓ Comando em Markdown (não implementado) — `commands/voice.md` · `voice`
✓ Escala de humor em texto puro — `skills/second-arrow/mood-scale/scale.md` · `scale`
✓ Referências filosóficas como arquivos de texto (stoic, daoist, confucian, metta, carnegie, askell, psychology) — `skills/second-arrow/references/stoic.md` · `stoic`
✗ Skill definida por documentos Markdown, não por código — `skills/second-arrow/SKILL.md` · `SKILL.md`
✗ Estrutura de plugin do Claude Code com marketplace.json e plugin.json como configuração — `.claude-plugin/marketplace.json` · `marketplace`
✗ Vozes de estilo em Markdown, uma por arquivo — `skills/second-arrow/voices/metta.md` · `metta`

### sudarshanchaudhari/kotlinsense — descartar

- Código: 23 arquivos, 9 KB; linguagens: sh 2 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (37.18 cobre LSP no próprio zylos; isso aqui só instala o kotlin-language-server de terceiro)

✓ Script de instalação apenas baixa e extrai o zip do kotlin-language-server de terceiro, verificando SHA-256 fixo — `scripts/install-kotlin-ls.sh` · `SERVER_ZIP_SHA256`
✓ Instalador PowerShell equivalente com verificação de checksum e troca atômica com .bak — `scripts/install-kotlin-ls.ps1` · `SERVER_ZIP_SHA256`
✓ Portão de versão Java 17+ antes de instalar — `scripts/install-kotlin-ls.ps1` · `javaMajor`
✓ Script de verificação pós-instalação que só checa binário, Java e PATH — `scripts/verify-install.sh` · `PASS`
✓ Instalação por link simbólico do binário em ~/.local/bin e ajuste de PATH — `scripts/install-kotlin-ls.sh` · `INSTALL_DIR`
✗ Estrutura de plugin Claude (marketplace/plugin.json) e skills apenas em Markdown, sem lógica executável — `skills/kotlin-diagnostics/SKILL.md` · `SKILL.md`
✗ Configuração LSP estática do repositório, sem implementação — `.lsp.json` · `.lsp.json`

### sunghwan2789/csharp-lsp-roslyn — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém somente três arquivos (dois JSON de plugin e um README), sem nenhum arquivo de código — `.claude-plugin/plugin.json` · `plugin.json`
✗ O trecho da seção de arquivos centrais está vazio: '(nenhum arquivo de código encontrado)', confirmando ausência de código real — `README.md` · `README.md`
✗ Registro de linguagens por bytes de código é 'nenhuma', ou seja, não há função, struct ou classe para inspecionar — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Não há arquivo de licença ('sem arquivo de licença'), o que impede qualquer reuso — `README.md` · `README.md`

### supermetrics-public/claude-marketing-plugin — descartar

- Código: 143 arquivos, 44 KB; linguagens: py 42 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts Python autônomos que analisam CSV de marketing e escrevem CSV de saída, sem depender de SDK — `plugins/supermetrics-marketing/skills/content-marketer/scripts/content_attribution.py` · `main`
✓ Score de influência de conteúdo composto por touchpoints first/middle/last mais bônus de engajamento — `plugins/supermetrics-marketing/skills/content-marketer/scripts/content_attribution.py` · `influence_score`
✓ Analisador de lacunas de palavras-chave contra concorrentes com score de oportunidade — `plugins/supermetrics-marketing/skills/content-marketer/scripts/content_gap_analyzer.py` · `suggest_content_type`
✓ Ranking composto por postos normalizados de CPC/CTR/lead rate — `plugins/supermetrics-marketing/skills/content-marketer/scripts/content_promotion_ranker.py` · `promotion_score`
✓ Classificador de páginas SEO em buckets (decaying, stuck_p2_p3, growing) por tendência mensal — `plugins/supermetrics-marketing/skills/content-marketer/scripts/seo_audit.py` · `classify`
✓ Score de engajamento 0-100 por conta ABM combinando anúncios, sessões web e reuniões — `plugins/supermetrics-marketing/skills/demand-gen/scripts/abm_engagement.py` · `engagement_score`
✓ Normalização por percentil dentro de cada plataforma antes de combinar métricas de vídeo — `plugins/supermetrics-marketing/skills/content-marketer/scripts/video_content_ranker.py` · `percentile_rank`
✗ Estrutura de plugin Claude com manifestos JSON e dezenas de SKILL.md, agentes apenas em Markdown — `plugins/supermetrics-marketing/.claude-plugin/plugin.json` · `plugin.json`

### swgillespie/unicode-categories — descartar

- Código: 8 arquivos, 457 KB; linguagens: rs 2 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: Dupla MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE))
- Serve ao zylos: nada
- Já no plano: não

✓ Trait de extensão sobre `char` com métodos de consulta por categoria Unicode (Ll, Lu, Cc, Po, etc.) — `src/lib.rs` · `UnicodeCategories`
✓ Implementação do trait para `char` faz busca binária em tabelas estáticas de chars — `src/lib.rs` · `table_binary_search`
✓ Tabelas geradas são arrays estáticos `&'static [char]` por categoria — `src/tables.rs` · `OTHER_CONTROL`
✓ Script Python gera as tabelas Rust baixando UnicodeData.txt do site oficial do Unicode — `scripts/unicode.py` · `generate_rows`
✓ Faixas CJK, Hangul e Tangut tratadas por `match` literal além das tabelas — `src/lib.rs` · `is_letter_other`
✓ Métodos agregados combinam subcategorias (letra, marca, número, pontuação, símbolo, separador) — `src/lib.rs` · `is_punctuation`
✓ Testes unitários embutidos verificam o comportamento dos métodos — `src/lib.rs` · `tests`

### szilu/ux-designer-skill — descartar

- Código: 34 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada como código. No máximo, os textos de UX (incluindo 26a/26b sobre CLI/TUI) poderiam virar conteúdo de skill de design, mas o plano já cobre skills (37.12, F33/F38) e nada aqui é mecanismo.
- Já no plano: parcialmente: skills e carregamento progressivo já cobertos em 37.12 e F33/F38; o conteúdo específico de UX não corresponde a nenhum item

✓ O repositório não contém nenhum arquivo de código; linguagens (bytes de código): nenhuma e nenhum arquivo de código encontrado — `README.md` · `SKILL.md`
✓ Conteúdo é documentação de referência de UX organizada em 34 arquivos Markdown — `SKILL.md` · `references`
✓ Inclui referências específicas para CLI e TUI (26a-cli-design, 26b-terminal-output-and-tui) — `references/26a-cli-design.md` · `26b-terminal-output-and-tui.md`
✓ Não há funções, structs ou classes — são apenas textos de instruções/knowledge — `references/14-ai-ux-patterns.md` · `references`
✗ Tópicos das referências abrangem leis de UX, acessibilidade, design visual, arquitetura de informação, design de formulários, mobile UX — `references/02-laws-of-ux.md` · `01-core-principles.md`
✗ Licença MIT — `LICENSE` · `LICENSE`

### taehyunan-99/dalykit — descartar

- Código: 51 arquivos, 3 KB; linguagens: ps1 2 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — skills genéricas de ciência de dados em texto puro para o Claude Code; o zylos já cobre skills (37.12, 32.9, 35.4) com assinatura, carregamento progressivo e integridade, e nenhum mecanismo de código aqui é reaproveitável.
- Já no plano: 37.12 (skills completas), 32.9/35.4 (integridade e assinatura de plugins/skills), F33 trilha de skills

✓ Script PowerShell que sincroniza o bundle do plugin (pastas .claude-plugin, shared, skills, templates) para ~/.claude/plugins/dev/dalykit para teste local com `claude --plugin-dir` — `scripts/install.ps1` · `$TargetRoot`
✓ Script bash equivalente de sincronização que copia recursivamente as pastas do plugin para o diretório de dev do Claude Code — `scripts/install.sh` · `TARGET_ROOT`
✓ Script PowerShell de desinstalação que apenas remove o diretório do bundle de dev — `scripts/uninstall.ps1` · `Remove-Item`
✓ Script bash de desinstalação que só apaga ~/.claude/plugins/dev/dalykit — `scripts/uninstall.sh` · `TARGET_ROOT`
✗ Diretório de skills inteiramente composto por documentos Markdown (sem código): SKILL.md, guias de relatório, catálogo de modelos e padrões de células para análise estatística/EDA/ML — `skills/stat/SKILL.md` · `(sem símbolo de código — o arquivo é documentação em Markdown, sem função, struct ou classe)`
✗ Empacotamento como plugin do Claude Code via marketplace (plugin.json e marketplace.json), sem lógica de execução própria — `.claude-plugin/plugin.json` · `(sem trecho de código com símbolos)`

### taiki-e/portable-atomic — descartar

- Código: 260 arquivos, 326 KB; linguagens: rs 57 arq., sh 9 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OR MIT (SPDX nos fontes e arquivos LICENSE-APACHE/LICENSE-MIT; o resumo diz 'sem arquivo de licença' mas a árvore traz LICENSE-APACHE e LICENSE-MIT))
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece tipos atômicos portáveis incluindo AtomicI128/AtomicU128 e AtomicF32/AtomicF64 para todas as arquiteturas — `src/lib.rs` · `AtomicF64`
✓ Implementações de atomics de 128 bits por arquitetura (aarch64, powerpc64, riscv64, s390x, x86_64) com assembly inline e intrínsecos para Miri/sanitizers — `src/imp/atomic128/mod.rs` · `x86_64`
✓ Fallback baseado em 67 seqlocks globais distribuídos por endereço, adaptado do AtomicCell do crossbeam-utils — `src/imp/fallback/mod.rs` · `optimistic_read`
✓ Fallback por desabilitar interrupts ou critical-section para alvos sem CAS (AVR, MSP430, RISC-V sem extensão A) — `src/imp/interrupt/mod.rs` · `compare_exchange`
✓ Macros cfg que expõem ou ocultam tipos conforme a largura atômica disponível do alvo — `src/cfgs.rs` · `cfg_has_atomic_64`
✓ Detecção em tempo de execução de recursos (ex.: cmpxchg16b no x86_64) com módulos de detecção por arquitetura — `src/imp/detect/x86_64.rs` · `detect`
✓ Testes de assembly por alvo comparando codegen em dezenas de arquivos .asm (aarch64, s390x, xtensa etc.) — `tests/asm-test/tests/test.rs` · `test`

### testifyprep/typedeck-claude-plugin — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com 3 arquivos e zero bytes de código em qualquer linguagem — `.claude-plugin/plugin.json` · `plugin`
✓ Único conteúdo além do manifesto é um skill declarativo de geração de slides — `skills/generate-slides/SKILL.md` · `generate-slides`
✗ Sem arquivo de licença — `README.md` · `README`
✗ Nenhum arquivo .rs, .py, .ts ou outro trecho de código foi encontrado na árvore — `skills/generate-slides/SKILL.md` · `SKILL`

### the911fund/skill-of-skills — descartar

- Código: 27 arquivos, 20 KB; linguagens: py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de pontuar skills/candidates por ajuste à tarefa, confiança da fonte e manutenção poderia inspirar a curadoria de skills do item 37.12 e o catálogo de índice sob demanda (34.21), mas o código é um protótipo Python para n8n, sem nada portável direto. Os avisos de aprovação para integrações com side-effects já são cobertos pelo F14/F15.
- Já no plano: 37.12 (skills completas), 34.21 (índice de ferramentas/skills só por nome), F14/F15 (aprovação de ações com efeito colateral)

✓ Roteador de skills pontua candidatos com pesos fixos (relevância 0.40, qualidade 0.20, confiança 0.15) e ordena por score com desempate de popularidade — `scripts/route_skills.py` · `score_candidate`
✓ Heurística de relevância lexical com stopwords, sinônimos e bônus de plataforma, capada a 0-1 — `scripts/route_skills.py` · `relevance`
✓ Sincroniza fontes oficiais de skills para um webhook n8n via API do GitHub, com dry-run — `scripts/sync_official_sources.py` · `discover_repo_paths`
✓ Valida um registro YAML simples (sources.yml) sem dependência externa, checando id, tipo e trust — `scripts/validate_sources.py` · `parse_sources`
✓ Smoke test do repositório que exige que skill oficial n8n vença repo genérico com muitas estrelas — `scripts/test_repository.py` · `require_contains`
✓ Gera avisos de risco quando a tarefa menciona credenciais/side-effects, pedindo aprovação explícita — `scripts/route_skills.py` · `route`
✓ Schema do payload de fonte enviado ao webhook, marcando is_official/is_verified pelo campo trust — `scripts/sync_official_sources.py` · `source_payload`

### theletterf/claude-mentor-mode — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um plugin/skill do Claude Code, não código executável — `skills/mentor/SKILL.md` · `mentor`
✓ Licença MIT presente como arquivo de licença, sem fontes associadas — `LICENSE` · `MIT`
✗ A árvore tem apenas 4 arquivos e nenhuma linguagem de código detectada (bytes de código: nenhuma) — `README.md` · `claude-mentor-mode`
✗ Configuração de plugin do Claude Code, sem lógica implementada — `.claude-plugin/plugin.json` · `plugin`
✗ Trechos dos arquivos centrais estão vazios: nenhum arquivo de código encontrado — `skills/mentor/SKILL.md` · `SKILL.md`

### thepaperscompany/niw-skills — descartar

- Código: 197 arquivos, 36 KB; linguagens: py 12 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — é conteúdo de domínio jurídico, não mecânica de agentes. No máximo, a ideia de integridade de skills já está coberta por 32.9/35.4.
- Já no plano: 32.9 e 35.4 cobrem integridade/assinatura de skills e plugins; os verificadores de citação/manifesto não têm equivalente necessário

✓ Validador de manifesto de evidências que analisa tabela Markdown e checa citações [Exhibit id=...] contra itens não arquivados — `skill-lib/check_manifest.py` · `check_draft`
✓ Guarda de data de arquivamento que sinaliza datas posteriores ao filing date e linguagem de reescopo do endeavor — `skill-lib/filing_date_guard.py` · `read_filing_date`
✓ Verificador de citações literais que normaliza Unicode/whitespace e compara trechos citados com os arquivos-fonte — `skill-lib/verify_quotes.py` · `parse_excerpts`
✓ Checksum SHA-256 sobre as aspas extraídas de um pacote de conhecimento para detectar alteração silenciosa de citações — `scripts/check_quote_integrity.py` · `quotations`
✓ Checker de links internos que garante que references/*.md e scripts mencionados num SKILL.md foram realmente empacotados na skill — `scripts/check_links.py` · `REF_MENTION`
✓ Scanner CI que falha se materiais públicos contêm alegações proibidas (qualidade de advogado, garantia de aprovação) com allowlist e detecção de negação — `scripts/check_claims.sh` · `looks_negated`
✓ Suite de evals com fixtures de caso e graders por cenário para as skills de NIW — `tests/run_evals.py` · `run_evals`
✗ Skills são essencialmente documentos Markdown com referências empacotadas em .skill e um plugin.json do Claude, sem código de agente em Rust ou outro runtime — `thepapers-niw/.claude-plugin/plugin.json` · `plugin.json`

### ton-blockchain/teps — descartar

- Código: 20 arquivos, 2 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python que analisa cabeçalhos Markdown de propostas TEP e gera um índice em tabela por status — `parse_headers.py` · `TEP`
✓ Classe com parsers de campos por expressão regular (TEP, title, status, authors) e construtor a partir de texto cru — `parse_headers.py` · `from_raw`
✓ Função que varre a pasta text/ listando arquivos .md e devolve objetos TEP ordenados por número — `parse_headers.py` · `get_teps`
✓ Conteúdo do repositório são documentos de padrões do TON (carteiras, NFT, jettons, DNS, TON Connect), não código — `text/0115-ton-connect.md` · `ton-connect`
✓ Geração da tabela final de índice usando a biblioteca externa py-markdown-table — `parse_headers.py` · `markdownTable`
✓ Template padrão para novas propostas TEP, documento sem lógica — `0000-template.md` · `template`

### tools-enerix/claude-sxo-skill — descartar

- Código: 38 arquivos, 2 KB; linguagens: sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada: é conteúdo de skill para Claude Code em domínio de marketing web, sem código Rust ou mecanismo generalizável.
- Já no plano: não

✓ Script de instalação que apenas copia SKILL.md e templates HTML para ~/.claude/skills, sem lógica além de cp/mkdir — `install.sh` · `SKILL_DIR`
✓ Desinstalação que só remove os diretórios das quatro skills (sxo-analyze, sxo-wireframe, sxo-prototype, sxo-persona) — `uninstall.sh` · `SKILL_DIR`
✓ O repositório inteiro contém apenas 2 arquivos shell (2 KB de código); o resto são documentos Markdown, templates HTML e zips de exemplo — `README.md` · `SKILL.md`
✓ Skills são voltadas a análise de SERP, wireframe, página protótipo e persona para marketing — domínio sem relação com gateway de modelos, agentes ou sandbox — `SKILL.md` · `sxo-analyze`
✗ Referências são documentos de apoio (limiares de Core Web Vitals, API DataForSEO, modo fallback, captura de screenshot), não código executável — `references/dataforseo-api.md` · `fallback-mode.md`

### topsy31/ice — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore tem 12 arquivos, todos Markdown ou JSON de configuração, e o resumo indica 'nenhum arquivo de código encontrado' com zero bytes de código em qualquer linguagem — `README.md` · `README`
✗ O único conteúdo de plugin é manifesto de marketplace do Claude Code, não código executável — `.claude-plugin/marketplace.json` · `marketplace`
✗ O plugin expõe apenas SKILL.md (prompts/instruções em Markdown) nas skills ice, challenge, q e verify — `plugin/skills/ice/SKILL.md` · `SKILL`
✗ Não há arquivo de licença no repositório — `LICENSE` · `-`

### travisvn/awesome-claude-skills — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Contém apenas um guia de contribuição, típico de lista curada — `CONTRIBUTING.md` · `CONTRIBUTING`
✗ Repositório sem nenhum arquivo de código; apenas documentos — `README.md` · `README`
✗ Sem arquivo de licença detectado — `README.md` · `README`
✗ Ignora artefatos locais apenas — `.gitignore` · `.gitignore`

### traylinx/traylinx-search-engine-mcp-server — descartar

- Código: 12 arquivos, 16 KB; linguagens: sh 1 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de código; é um wrapper fino de uma API de busca proprietária (endpoint em DigitalOcean) que exigiria chave de terceiros. O formato de resposta com citações e embedded_resource já é coberto pelo cliente MCP (37.16) e pela ferramenta HTTP (28.7).
- Já no plano: não

✓ Servidor MCP via SDK oficial com transporte stdio que registra apenas uma ferramenta 'search' com query e filtro de recência — `src/index.ts` · `AGENTIC_SEARCH_TOOL`
✓ Função que chama a API externa de busca via POST /v1/chat/completions com timeout de 90 s via AbortController — `src/index.ts` · `callAgenticSearchApi`
✓ Tratadores de requisição MCP listTools/callTool implementados com os schemas do SDK — `src/index.ts` · `ListToolsRequestSchema`
✓ Exige chave de API em variável de ambiente e sai imediatamente se ausente — `src/index.ts` · `AGENTIC_SEARCH_API_KEY`
✓ Resposta devolvida como texto com citações formatadas e um embedded_resource com metadados/resultados — `src/index.ts` · `ApiResponse`
✓ Logger próprio para stderr com níveis configuráveis por LOG_LEVEL — `src/index.ts` · `LOG_LEVEL`
✗ Script de build que só roda npm install e npm run build — `build.sh` · `build.sh`

### trentiums/seo-intelligence — descartar

- Código: 65 arquivos, 104 KB; linguagens: py 17 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um plugin de domínio SEO em Python, não infraestrutura de agentes. No máximo serviria como exemplo de plugin MCP de terceiros, o que o plano já cobre genericamente (27A/37.16).
- Já no plano: não

✓ Expõe 12 ferramentas MCP via FastMCP, como analyze_page e compare_with_competitors, para análise SEO — `server.py` · `analyze_page`
✓ Faz crawling de páginas com httpx e parsing HTML, extraindo títulos, headings, links, imagens e schema — `crawler.py` · `parse_page`
✓ Calcula score SEO 0-100 ponderado por título, meta, headings, conteúdo, links, imagens e schema — `analyzer.py` · `calculate_seo_score`
✓ Compara página do usuário contra concorrentes dimensão por dimensão e gera relatório de lacunas — `analyzer.py` · `compare_pages`
✓ Agrupa palavras-chave por sobreposição de URLs no SERP e detecta canibalização — `content.py` · `cluster_keywords`
✓ Verifica citação de domínio em Perplexity, OpenAI e Google SGE (AEO) — `ai_search.py` · `analyze_aeo_visibility`
✓ Auditoria estática de WCAG (alt, lang, viewport, labels) com score percentual — `accessibility_seo.py` · `analyze_accessibility`

### trunk-io/claude-code-plugin — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — no máximo inspiração textual para skills sobre testes flaky, mas o item 37.12 do plano já cobre skills com carregamento progressivo e o 34.5 cobre investigador de CI vermelho.
- Já no plano: 37.12 (skills completas) e 34.5 (investigador de CI) cobrem o tema; nada do mecanismo do repo serve

✓ O repositório é um plugin do Claude Code composto apenas por arquivos de documentação e manifestos, sem nenhum byte de código (linguagens: nenhuma) — `.claude-plugin/plugin.json` · `plugin`
✓ Define um marketplace de plugin com metadados de publicação — `.claude-plugin/marketplace.json` · `marketplace`
✓ Referência MCP declarada em JSON, mas sem implementação de servidor — `.mcp.json` · `mcpServers`
✗ Comandos em Markdown para diagnosticar testes flaky do Trunk CI — `commands/why-flaky.md` · `why-flaky`
✗ Skill documental sobre padrões de testes flaky, sem lógica executável — `skills/flaky-test-patterns/SKILL.md` · `SKILL`
✗ Skill de configuração do Trunk CI em texto puro — `skills/trunk-ci-setup/SKILL.md` · `SKILL`
✗ Comando de configuração de uploads também é só documentação — `commands/setup-uploads.md` · `setup-uploads`

### ucdavis/ai-skills-registry — descartar

- Código: 77 arquivos, 25 KB; linguagens: js 6 arq., ts 6 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: o formato de skills e lockfile já está coberto pelas fases de skills do plano (37.12, F33/F38); a ideia de assinatura/integridade de skills já aparece em 35.4 e 32.9. No máximo servir de referência de layout de catálogo de skills.
- Já no plano: 37.12 (skills completas), 37.13 (subagentes), 34.9, 32.9 e 35.4 (integridade/assinatura de skills e plugins)

✓ CLI em TypeScript com comandos list/search/info/install/install-all/init via Commander — `src/index.ts` · `installAll`
✓ Baixa arquivos de skill via fetch do GitHub raw e grava em .ai-skills/<concept>-<language>/ — `src/install.ts` · `downloadSkillFiles`
✓ Instalação nativa por agente com estratégias commands-dir, append, skill-folder e dir — `src/install.ts` · `applyNativeInstall`
✓ Lockfile .ai-skills.json com entradas id/agent/version e instalação em lote — `src/install-all.ts` · `SkillsLockfile`
✓ Índice do registro buscado de skills.json/agents.json remotos com fallback local — `src/list.ts` · `fetchRegistryIndex`
✓ Lint de frontmatter YAML obrigatório (name e description) nos SKILL.md — `scripts/lint-frontmatter.js` · `extractFrontmatter`
✗ Conteúdo é predominantemente Markdown de skills (testing, code-review, git-workflow etc.), sem código executável nos skills — `skills/testing-python/SKILL.md` · `SKILL.md`

### useai-pro/openclaw-skills-security — descartar

- Código: 32 arquivos, 10 KB; linguagens: py 2 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (integridade de skills/plugins já coberta por 32.9 e 35.4, mas este repo não fornece mecanismo para isso)

✓ Valida frontmatter YAML de SKILL.md (campos obrigatórios, semver, permissões booleanas, trust-score 0–100) — `scripts/validate_skills.py` · `validate_skill`
✓ Gera catálogo em Markdown/JSON/CSV a partir dos SKILL.md e atualiza o README entre marcadores — `scripts/generate_catalog.py` · `flatten_skill`
✓ Wrapper Node que apenas invoca o script Python com spawnSync — `scripts/generate-catalog.mjs` · `spawnSync`
✓ Skills são só Markdown de instruções (prompt guard, sandbox guard, credential scanner etc.), sem implementação — `skills/prompt-guard/SKILL.md` · `SKILL.md`
✓ Metadados de auditoria por skill: kind, trust-score, permissões (file-read/file-write/network/shell) — `scripts/generate_catalog.py` · `perms_to_short`

### vaelen/gedcom-skills — descartar

- Código: 20 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório inteiro sem bytes de código em nenhuma linguagem; nenhum trecho de arquivo central existe — `README.md` · `nenhum símbolo de código aparece`
✗ Skills são só definições em Markdown, sem scripts ou implementação — `skills/read-gedcom/SKILL.md` · `nenhum símbolo de código aparece`
✗ Skills de busca e atualização de GEDCOM também apenas documentação em Markdown — `skills/search-gedcom/SKILL.md` · `nenhum símbolo de código aparece`
✗ Empacotado como plugin do Claude (marketplace/plugin), não como biblioteca ou serviço — `.claude-plugin/marketplace.json` · `nenhum símbolo de código aparece`
✗ Contém apenas arquivos de exemplo de dados genealógicos (.ged) e notas de parsing em docs — `examples/gedcom70/maximal70.ged` · `nenhum símbolo de código aparece`

### valyuai/skills — descartar

- Código: 48 arquivos, 13 KB; linguagens: mjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — é um cliente para um serviço de busca pago e fechado; o zylos já planeja ferramenta HTTP genérica (28.7) e OpenAPI (28.8), e o RAG próprio (F22) cobre busca local.
- Já no plano: não (nada específico; 28.7/28.8 e F22 já cobrem a necessidade genérica)

✓ CLI em Node que chama a API paga da Valyu (busca, answer, contents, deepresearch) com chave salva em ~/.valyu/config.json — `valyu-search/valyu-best-practices/scripts/valyu.mjs` · `apiRequest`
✓ Configurações fixas de busca por domínio (finance, paper, bio, patent, sec, economics, news) que só mapeiam fontes proprietárias da Valyu — `valyu-search/valyu-best-practices/scripts/valyu.mjs` · `SEARCH_CONFIGS`
✓ Chave de API lida de variável de ambiente VALYU_API_KEY ou de arquivo de configuração local — `valyu-search/valyu-best-practices/scripts/valyu.mjs` · `getApiKey`
✓ Criação de tarefa de deep research com callback via webhook e consulta de status — `valyu-search/valyu-best-practices/scripts/valyu.mjs` · `deepresearchCreate`
✗ Repositório é quase todo documentação de receitas de uso (busca acadêmica, finanças, notícias), sem biblioteca nem motor de código — `valyu-search/valyu-best-practices/references/search-recipes/multi-step-search-workflow.md` · `unnamed`
✗ Integrações descritas são guias para SDKs de terceiros (Anthropic, LangChain, LlamaIndex, OpenAI etc.), não código executável — `valyu-search/valyu-best-practices/references/integrations/mcp-server.md` · `unnamed`

### ren365/last-30-days-skill — indisponível

repositório inexistente ou privado

### sgoley/unofficial-tailscale-skills — indisponível

repositório inexistente ou privado

### somewhere-tech/claude-code-plugin — indisponível

repositório inexistente ou privado

### tigerpassnet/tigerpass-skill — indisponível

repositório inexistente ou privado

### user/plugin — indisponível

repositório inexistente ou privado

### user/plugin-name — indisponível

repositório inexistente ou privado
