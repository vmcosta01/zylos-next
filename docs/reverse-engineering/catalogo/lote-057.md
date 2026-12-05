# Catálogo — lote 057

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 1 · descartar 42 · indisponível 7 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [ooples/token-optimizer-mcp](https://github.com/ooples/token-optimizer-mcp) | garimpar | Código TypeScript real e sofisticado (proxy de compressão de requisições no fio, roteador sem estado de motores por prioridade, spill para disco, contabilidade em ledger) cuja mecânica de economia de tokens é reaproveitável como referência de design para o gateway do zylos, embora em outra linguagem. |
| 2 | [miltonian/vibecircle](https://github.com/miltonian/vibecircle) | descartar | App web social (Next.js/TS) com plugin de Claude Code para compartilhar posts; nada de Rust, gateway, sandbox, MCP ou agentes — sem mecanismo aproveitável ao zylos. |
| 3 | [mlgraham/coderocket-plugin](https://github.com/mlgraham/coderocket-plugin) | descartar | Sem nenhum código real: só arquivos Markdown, JSON de manifesto e um workflow de CI; é um plugin de skills/comandos para Claude Code, não código reaproveitável. |
| 4 | [mlobo2012/uk-smb-finance-accounting-plugin](https://github.com/mlobo2012/uk-smb-finance-accounting-plugin) | descartar | Plugin Python/Swift de domínio fiscal britânico (VAT, payroll, Companies House) para Claude, sem licença na raiz e sem mecanismo reaproveitável ao núcleo Rust do zylos. |
| 5 | [mohitkale/gcp-devkit](https://github.com/mohitkale/gcp-devkit) | descartar | Plugin Claude Code de skills/markdown para GCP, com dois hooks JS triviais; sem mecanismo reaproveitável para um projeto Rust de agentes. |
| 6 | [mohitkale/web-vitals-auditor](https://github.com/mohitkale/web-vitals-auditor) | descartar | Plugin/skills de Claude Code (markdown + hooks JS) para auditoria de Web Vitals, sem código Rust nem mecanismo reaproveitável ao zylos; os 2 arquivos JS são apenas detecção de contexto que injeta dicas de prompt. |
| 7 | [mossgreen/design-is-code-plugin](https://github.com/mossgreen/design-is-code-plugin) | descartar | Repositório sem código Rust ou mecanismo reutilizável: é só um plugin de skill em Markdown para Claude Code (disc/DISC) com um shell script de release — nada toca gateway, agentes, sandbox, MCP ou coordenação do zylos. |
| 8 | [mrgoonie/claudekit-skills](https://github.com/mrgoonie/claudekit-skills) | descartar | Coleção de skills/markdown para Claude Code com scripts Python/JS utilitários em Gemini; nada de Rust ou mecanismo reaproveitável que o plano já não cubra melhor. |
| 9 | [multica-ai/andrej-karpathy-skills](https://github.com/multica-ai/andrej-karpathy-skills) | descartar | Só arquivos Markdown e JSON de manifesto, nenhum código; é conteúdo de skills para Claude/Cursor, sem mecanismo reaproveitável. |
| 10 | [myrrlyn/tap](https://github.com/myrrlyn/tap) | descartar | Crate utilitário de ergonomia Rust (traits tap/pipe/conv em posição de sufixo), sem qualquer mecanismo de agente, gateway, ferramenta ou execução que interesse ao zylos. |
| 11 | [myrrlyn/wyz](https://github.com/myrrlyn/wyz) | descartar | Crate utilitário genérico de conveniências Rust (iterador bidirecional, wrappers de formatação, utilidades de Range, macro de saída), sem qualquer relação com agentes de IA, gateway, ferramentas ou coordenação do zylos. |
| 12 | [nakanosanku/ohmyskills](https://github.com/nakanosanku/ohmyskills) | descartar | Sem código real: é só um pacote de prompts de design estilo Claude Code (Markdown) com dois scripts shell de verificação; nada reaproveitável para o zylos e sem licença. |
| 13 | [neolabhq/context-engineering-kit](https://github.com/neolabhq/context-engineering-kit) | descartar | Coleção de skills/agentes em Markdown com pouco código real (ganchos TypeScript de exemplo do Claude Code e scripts bash), sem mecanismo reaproveitável para o núcleo Rust do zylos |
| 14 | [nessos666/context-bench](https://github.com/nessos666/context-bench) | descartar | Projeto Python pequeno (2 scripts duplicados) que injeta contexto por palavras-chave em hooks do Claude Code; mecanismo simplório já superado pelo plano de memória/contexto do zylos. |
| 15 | [nextlevelbuilder/ui-ux-pro-max-skill](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) | descartar | É um pacote de skills de UI/UX para Claude/assistentes de código (BM25 sobre CSVs de design) em Python/TS, sem relação com agentes Rust, gateway, MCP, sandbox ou coordenação do zylos |
| 16 | [oalders/talk-about-us](https://github.com/oalders/talk-about-us) | descartar | Repositório sem nenhum código real: apenas Markdown, JSON de manifesto e imagens; é um plugin/skill de documentação para Claude/Codex/OpenCode/ChatGPT, nada executável ou reaproveitável. |
| 17 | [obra/superpowers-marketplace](https://github.com/obra/superpowers-marketplace) | descartar | Não há código algum: só um marketplace.json, configurações locais e README — nada reaproveitável para o zylos. |
| 18 | [obra/superpowers-skills](https://github.com/obra/superpowers-skills) | descartar | A maior parte é coleção de SKILL.md (prosa/instruções) com scripts shell de manutenção do próprio repositório e uma ferramenta TypeScript de indexação de conversas específica do ecossistema Claude, sem mecanismo reaproveitável que o plano do zylos não cubra |
| 19 | [ocrwell/skill](https://github.com/ocrwell/skill) | descartar | É só um empacotador de instalação (copiar arquivos Markdown de skill para ~/.claude ou ~/.agents) em um único script mjs; sem motor, sem lógica reaproveitável e sem licença. |
| 20 | [oikon48/cc-frontend-skills](https://github.com/oikon48/cc-frontend-skills) | descartar | Repositório sem nenhum código real: são apenas arquivos Markdown/documentação de skills para Claude Code (0 bytes de código, nenhuma linguagem detectada), sem mecanismo executável reaproveitável para o zylos. |
| 21 | [omrajguru05/interruptions](https://github.com/omrajguru05/interruptions) | descartar | Sem nenhum código real: é só documentação/markdown de um 'skill' de processo (7 arquivos, 0 KB de código, nenhuma linguagem de programação) |
| 22 | [oneangrydba/claude-terraform-lsp-plugin](https://github.com/oneangrydba/claude-terraform-lsp-plugin) | descartar | Não há nenhum código: apenas JSON de configuração de plugin, .gitignore, LICENSE e README, sem função ou mecanismo aproveitável. |
| 23 | [op7418/guizang-social-card-skill](https://github.com/op7418/guizang-social-card-skill) | descartar | Skill de geração de cards sociais (HTML/CSS/JS + Swift/Python para Live Photo) sem relação com agentes de IA, gateway, MCP, RAG ou qualquer componente do zylos. |
| 24 | [overbafer999/claude-impact-analysis](https://github.com/overbafer999/claude-impact-analysis) | descartar | Hook JS único de análise de impacto para o Claude Code (regex sobre imports e exportações), informativo e sem mecanismo reaproveitável que o plano já não cubra melhor em Rust. |
| 25 | [pallets/flask](https://github.com/pallets/flask) | descartar | Flask é um microframework web em Python/WSGI, sem nenhum mecanismo reaproveitável em Rust para o zylos. |
| 26 | [pasie15/claude-trading-skills-marketplace](https://github.com/pasie15/claude-trading-skills-marketplace) | descartar | Repositório sem nenhum código executável: é só um marketplace de skills/plugins em Markdown para trading, sem licença e sem mecanismo implementado. |
| 27 | [pasie15/remotion-skills-marketplace](https://github.com/pasie15/remotion-skills-marketplace) | descartar | Repositório só de documentação Markdown de skills para Remotion (renderização de vídeo em React), sem nenhum código executável nem licença; nada mecanicamente reaproveitável ao zylos. |
| 28 | [petermalmkjaer/content-analysis-plugin](https://github.com/petermalmkjaer/content-analysis-plugin) | descartar | Plugin de análise de conteúdo qualitativa (GoEmotions, codebook, kappa) para Claude/agentses de código; quase tudo é documentação e protocolo de benchmark, sem mecanismo reaproveitável ao plano do zylos |
| 29 | [peterzan/vantage-plugins](https://github.com/peterzan/vantage-plugins) | descartar | Repositório sem nenhum código (0 bytes, 68 arquivos .md/.json): só coleções de skills/comandos em Markdown para plugins de raciocínio (história, filosofia, psicologia, retórica, sociologia), nada mecanicamente reaproveitável. |
| 30 | [pleaseprompto/google-ai-mode-skill](https://github.com/pleaseprompto/google-ai-mode-skill) | descartar | Skill Python que raspa o Google AI Mode com navegador anti-detecção (patchright); sem licença, frágil contra seletor e fora do escopo Rust do zylos. |
| 31 | [prisma/claude-plugin](https://github.com/prisma/claude-plugin) | descartar | Não há código real: são apenas 2 arquivos de configuração (plugin.json e .mcp.json), sem nenhum byte de código, trechos ou licença, e a correção confirma que não há símbolos verificáveis no conteúdo |
| 32 | [project-white-rabbit/bitfab-claude-plugin](https://github.com/project-white-rabbit/bitfab-claude-plugin) | descartar | Plugin TypeScript para o Claude Code (painel de UI de experimentos do bitfab) acoplado ao engine 'claude-code', sem Rust, sem licença e sem mecanismo reaproveitável fora desse ecossistema. |
| 33 | [project-white-rabbit/peek-claude-plugin](https://github.com/project-white-rabbit/peek-claude-plugin) | descartar | Plugin TypeScript cliente do serviço externo gopeek.ai para memória/telemetria do Claude Code, com hooks finos e lógica quase toda no servidor remoto; cobre por itens que o plano já tem (F22, 37.3, 37.12) e está marcado DEPRECATED.md. |
| 34 | [pybind/pybind11](https://github.com/pybind/pybind11) | descartar | Biblioteca C++ de bindings Python; código real existe, mas nada se aplica a um projeto Rust de agentes de IA e o plano não tem lacuna que ele cubra. |
| 35 | [pyo3/pyo3](https://github.com/pyo3/pyo3) | descartar | PyO3 é a ponte Rust↔Python (bindings do CPython via FFI/GIL); mecanismo sólido e real, mas nada disso toca gateway de modelos, agentes, sandbox de código, RAG, MCP ou coordenação — é infra de embedding de Python, fora do escopo do plano. |
| 36 | [pyo3/python3-dll-a](https://github.com/pyo3/python3-dll-a) | descartar | Código real, mas é uma ferramenta de build especializada (geração de bibliotecas de importação de python3.dll no Windows via dlltool), sem mecanismo reaproveitável para agentes de IA; o plano não precisa compilar extensões Python nativas. |
| 37 | [pytest-dev/pluggy](https://github.com/pytest-dev/pluggy) | descartar | Biblioteca madura de sistema de hooks 1:N em Python; não há mecanismo que o plano do zylos (Rust, com skills/plugins próprios e assinatura) ainda não cubra. |
| 38 | [python/pythoncapi-compat](https://github.com/python/pythoncapi-compat) | descartar | Header C de compatibilidade da API do Python, sem relação com agentes de IA, gateway, MCP, RAG ou qualquer componente do zylos. |
| 39 | [pytorch/pytorch](https://github.com/pytorch/pytorch) | descartar | Framework de ML em C++/Python sem relação com gateway/agentes Rust do zylos; o único trecho tangencial (skills de agente em .agents/skills) é só documentação Markdown, não código reaproveitável. |
| 40 | [qingquanyao/xilinx-skill](https://github.com/qingquanyao/xilinx-skill) | descartar | Só documentação Markdown de domínio Xilinx/FPGA com scripts de instalação que copiam arquivos; nenhum mecanismo de código executável reaproveitável para o zylos. |
| 41 | [qressy/10x-claude-plugin](https://github.com/qressy/10x-claude-plugin) | descartar | MCP server TypeScript de compras em Shopify, domínio sem relação com o zylos e sem mecanismo genérico novo que o plano não cubra |
| 42 | [raidcoregg/nexus](https://github.com/raidcoregg/nexus) | descartar | C++ Windows para injetar addons no jogo Guild Wars 2 (DLL proxy, hooks D3D, overlay ImGui) — sem relação com agentes de IA em Rust do zylos. |
| 43 | [rainyuniverse/mcp-webscout](https://github.com/rainyuniverse/mcp-webscout) | descartar | Servidor MCP Python de busca/fetch web (DuckDuckGo + Crawl4AI) funcional mas sem licença, dependendo de proxy local fixo e já coberto pelas capacidades web/RAG do zylos. |
| 44 | [ml/skillclaw](https://github.com/ml/skillclaw) | indisponível | repositório inexistente ou privado |
| 45 | [mturac/skill-hunter](https://github.com/mturac/skill-hunter) | indisponível | repositório inexistente ou privado |
| 46 | [muratcankoylan/digital-brain-skill](https://github.com/muratcankoylan/digital-brain-skill) | indisponível | repositório inexistente ou privado |
| 47 | [mygigsters/mygigsters-super-plugin](https://github.com/mygigsters/mygigsters-super-plugin) | indisponível | repositório inexistente ou privado |
| 48 | [opendeploy-dev/opendeploy-claude-plugin](https://github.com/opendeploy-dev/opendeploy-claude-plugin) | indisponível | repositório inexistente ou privado |
| 49 | [pkaldone/substrate-mcp-plugin](https://github.com/pkaldone/substrate-mcp-plugin) | indisponível | repositório inexistente ou privado |
| 50 | [proportione/proportione-plugins](https://github.com/proportione/proportione-plugins) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### ooples/token-optimizer-mcp — garimpar

- Código: 5388 arquivos, 182 KB; linguagens: mjs 1630 arq., ts 354 arq., sh 34 arq., py 30 arq., js 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A mecânica do roteador de conteúdo por prioridade com reivindicação por forma e motores registráveis, o piso de economia medido em turnos (não só bytes) e o spill com marcador/stamp servem de referência concreta para os itens 25.2 e 35.8 do plano (poda de resultados e contexto em camadas) no gateway do zylos. O 'learn' de transcritos locais vira regras de instruções dialoga com 32.20/37.12. O 'inspect' com ledger auditável é modelo para o livro de evidências do F14.
- Já no plano: 25.2 (eficiência de tokens), 35.8 (contexto em 3 camadas), 34.20 (memória em camadas), 37.12 (skills), F14.4/14.5 (livro de evidências/uma entrada por chamada) cobrem os objetivos, mas não o mecanismo do proxy no fio; o ganho está no design, não no código direto

✓ Roteador de compressão sem estado com registro de motores por prioridade (diff 70, json 60, search 50, log 40, code 30, prose 10, records 5) que reivindicam o conteúdo por forma — `src/compress/router.ts` · `registerEngine`
✓ Função que move blocos inteiros para fora da requisição gravando marcador com stamp e caminho de recuperação (spill), só no bloco mais externo e acima de 4000 bytes — `src/compress/router.ts` · `moveOut`
✓ Proxy HTTP que reescreve a requisição de saída, só em loopback (127.0.0.1), encaminha credenciais verbatim e recusa upstream não configurado fora das rotas Anthropic — `src/proxy/server.ts` · `defaultUpstreamServes`
✓ Piso de economia proporcional (MIN_SAVING_SHARE 0.005) medido em custo por turnos extras de leitura de elisões, com contabilidade por requisição (AccountingRecord) — `src/proxy/server.ts` · `ProxySummary`
✓ CLI de inspeção que responde 'o que o proxy fez nas últimas requisições', lendo janela viva do supervisor ou ledger JSONL, com modo --audit comparando capture e ledger — `src/inspect/cli.ts` · `parseArguments`
✓ Comando que lê transcritos locais de agentes de código, analisa falhas recorrentes e escreve regras no arquivo de instruções do agente só com --write — `src/learn/cli.ts` · `selectPlugins`
✓ CLI de rollout que resolve canais/features de runtime e imprime o que está ligado e por quê, com --strict para falhar em CI — `src/rollout/cli.ts` · `resolveRollout`
✓ Corte de contexto de subagentes e roteamento de subagente somente-leitura para outro modelo — `src/proxy/server.ts` · `trimSubagentContext`

### miltonian/vibecircle — descartar

- Código: 152 arquivos, 32 KB; linguagens: ts 51 arq., tsx 44 arq., js 7 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ App web em Next.js com banco Neon via Drizzle ORM, sem nenhum código Rust no repositório — `apps/web/src/lib/db/index.ts` · `getDb`
✓ Plugin de Claude Code que detecta atividade de código (commits, PRs, mudanças não commitadas) e sugere compartilhar via systemMessage, sem bloquear o turno — `packages/plugin/scripts/detect-activity.js` · `suggest`
✓ Fluxo de autenticação de device code do plugin: pede código, abre navegador e faz polling a cada 2 segundos salvando token no config local — `packages/plugin/scripts/device-auth.js` · `main`
✓ Cliente HTTP do plugin com Bearer token e upload multipart que sempre retorna null em falha e sai com código 0 — `packages/plugin/scripts/lib/api-client.js` · `uploadFile`
✓ Config persistido em ~/.vibecircle com migração automática de formato de círculo único para múltiplos círculos — `packages/plugin/scripts/lib/config.js` · `getConfig`
✓ Postagem no feed com metadados de git e tickets, screenshot e blocos ricos em JSON lido de arquivo — `packages/plugin/scripts/post-to-circle.js` · `parseArgs`
✓ Captura de screenshot com Playwright/Puppeteer procurando dev server em portas comuns ou URL de preview da Vercel — `packages/plugin/scripts/capture-screenshot.js` · `screenshotWithPlaywright`

### mlgraham/coderocket-plugin — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código em nenhuma linguagem; a árvore contém apenas .md, .json e um workflow — `README.md` · `coderocket`
✓ Manifesto de plugin do Claude Code (marketplace), não biblioteca nem binário — `.claude-plugin/plugin.json` · `plugin`
✓ Comandos como arquivos de prompt Markdown, não implementação — `commands/deploy.md` · `deploy`
✓ Comando de revisão em Markdown sem código associado — `commands/review.md` · `review`
✗ Skill definida só como documento Markdown (geração de CI/CD), sem lógica executável — `skills/cicd-generation/SKILL.md` · `SKILL`
✗ Configuração MCP apenas como apontador JSON, sem servidor implementado — `.mcp.json` · `mcpServers`

### mlobo2012/uk-smb-finance-accounting-plugin — descartar

- Código: 49 arquivos, 58 KB; linguagens: py 9 arq., swift 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (apenas finance-uk/LICENSE, tipo não confirmado no trecho))
- Serve ao zylos: nada. O único padrão com algum eco — tabela de dados versionada com vigência e fonte citada — é específico de fiscalidade britânica e o zylos não tem fase de domínio financeiro; o pipeline de faturas depende de ferramentas externas (pdftoppm, openpyxl) fora do escopo.
- Já no plano: não

✓ Calculadores de imposto determinísticos que consultam tabelas de taxas locais com janela de vigência (effective_from/effective_to) e retornam a fonte de cada valor — `finance-uk/tools/compute_tax.py` · `compute_corporation_tax_band`
✓ Motor de prazos com linguagem pequena de regras por tipo (fixed_day_second_following_month, months_and_days_after, days_after) sobre tabela JSON — `finance-uk/tools/common.py` · `compute_deadline`
✓ Lookup de parâmetros com erro estruturado contextualizado (ok/error/message/context) em vez de exceções cruas — `finance-uk/tools/common.py` · `LookupErrorWithContext`
✓ Conversão de PDFs de faturas em PNGs por página com pdftoppm/pdfinfo, recortes de cabeçalho/rodapé e manifest — `finance-uk/skills/scan-invoices/scripts/convert_pdfs.py` · `render_pages`
✓ Mesclagem e validação de lotes de extração de faturas com tolerâncias monetárias em Decimal (net+VAT=gross, somas de itens) — `finance-uk/skills/scan-invoices/scripts/merge_results.py` · `make_flag`
✓ Geração de planilha Excel com abas de registro, resumo de VAT por fórmulas COUNTIF/SUMIF e formatação condicional — `finance-uk/skills/scan-invoices/scripts/build_workbook.py` · `build_invoice_register`
✗ Testes com fixtures JSON para calculadoras, prazos, formulários e taxas — `finance-uk/tests/test_data_tools.py` · `test_data_tools`
✗ Empacotado como plugin Claude (plugin.json e .mcp.json), skills em Markdown e 1 script Swift de OCR — `finance-uk/.claude-plugin/plugin.json` · `plugin`

### mohitkale/gcp-devkit — descartar

- Código: 32 arquivos, 4 KB; linguagens: js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook pós-ferramenta lê stdin JSON do Claude Code e injeta dicas textuais via regex quando o comando Bash casa com terraform/gcloud — `hooks/post-tool-use.js` · `hookSpecificOutput`
✓ Hook de início de sessão detecta arquivos de projeto GCP (.tf, app.yaml, firestore.rules) e imprime contexto adicional — `hooks/session-start.js` · `findings`
✗ Skills são apenas documentos Markdown de instruções (sem código executável) — `skills/terraform-gcp/SKILL.md` · `SKILL.md`
✗ Agentes são arquivos Markdown de prompt (gcp-forensics, migration-planner, terraform-author) — `agents/gcp-forensics.md` · `gcp-forensics.md`
✗ Testes são um runner JS mínimo que valida os fixtures de contexto — `tests/run.js` · `run.js`
✗ Comandos slash são documentos Markdown, não implementações — `commands/doctor.md` · `doctor.md`

### mohitkale/web-vitals-auditor — descartar

- Código: 32 arquivos, 5 KB; linguagens: js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook PostToolUse que intercepta comandos Bash e injeta dicas de prompt quando detecta builds (npm/next/vite/nuxt build) ou comandos lighthouse — `hooks/post-tool-use.js` · `hookSpecificOutput`
✓ Hook SessionStart que verifica existência de configs (lighthouserc, next.config, vite.config) e escreve texto additionalContext com sugestões de comandos — `hooks/session-start.js` · `findings`
✓ Teste de validação que roda os hooks com fixtures de contexto (empty, with-next, with-vite) e compara saída esperada — `tests/run.js` · `run`
✓ Agentes definidos apenas como prompts markdown (perf-forensics, vitals-interpreter), sem implementação — `agents/vitals-interpreter.md` · `vitals-interpreter`
✗ Skills do repositório são só documentos markdown orientando chamadas a npx lighthouse e análise de bundle, sem código executável — `skills/lighthouse-audit/SKILL.md` · `SKILL.md`
✗ Manifesto de plugin do Claude Code empacotando skills, commands, agents e hooks para marketplace — `.claude-plugin/plugin.json` · `plugin.json`

### mossgreen/design-is-code-plugin — descartar

- Código: 10 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. O zylos já tem skills, gating de integridade (35.4) e pipeline próprio de release/CI; este repo é conteúdo de skill específico de Claude Code.
- Já no plano: não

✓ Único código executável do repositório é um script bash de release que bumpa versão, valida CHANGELOG e cria tag git — `scripts/release.sh` · `REPO_ROOT`
✓ Guardas de release: recusa tag existente e working tree com mudanças não commitadas — `scripts/release.sh` · `UNSTAGED`
✓ Conteúdo central é uma skill em Markdown sobre perfis comportamentais DISC, não software — `skills/disc/SKILL.md` · `disc`
✓ Metadados de plugin/marketplace do Claude Code, sem lógica — `.claude-plugin/plugin.json` · `version`
✗ Material de referência Java/Spring dentro da mesma skill de conteúdo — `skills/disc/java_spring.md` · `java_spring`
✗ Manifest de marketplace do Claude Code, apenas distribuição de plugin — `.claude-plugin/marketplace.json` · `marketplace`

### mrgoonie/claudekit-skills — descartar

- Código: 692 arquivos, 74 KB; linguagens: py 59 arq., js 18 arq., sh 3 arq., ts 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (apenas THIRD_PARTY_NOTICES.md e LICENSE.txt pontuais de skills de documentos))
- Serve ao zylos: nada
- Já no plano: F27 (MCP completo, 27.1-27.28), F37.12 (skills completas), F22 (fatiamento/extração de documentos) já cobrem com sobra o que há aqui

✓ CLI TypeScript de gerenciamento MCP que lista ferramentas, prompts e recursos e chama ferramentas via MCPClientManager — `.claude/skills/mcp-management/scripts/cli.ts` · `MCPClientManager`
✓ Helper comum de detecção de chave de API Gemini com busca em 5 locais de .env e suporte a Vertex AI — `.claude/skills/common/api_key_helper.py` · `find_api_key`
✓ Conversor de documentos (PDF, DOCX, imagens) para Markdown usando a API Gemini com upload pela File API — `.claude/skills/ai-multimodal/scripts/document_converter.py` · `convert_to_markdown`
✓ Processamento em lote de mídia (áudio, imagem, vídeo) pela API Gemini com retry e geração de imagens — `.claude/skills/ai-multimodal/scripts/gemini_batch_process.py` · `batch_process`
✓ Otimizador de mídia via ffmpeg/Pillow para caber nos limites da API (compressão, redimensionamento, divisão de vídeo) — `.claude/skills/ai-multimodal/scripts/media_optimizer.py` · `optimize_video`
✓ Gerador interativo de configuração do better-auth com escolha de banco/ORM e métodos de autenticação — `.claude/skills/better-auth/scripts/better_auth_init.py` · `BetterAuthInit`
✗ Repositório é majoritariamente documentação de skills (SKILL.md, referências, esquemas OOXML), não um sistema executável — `.claude/skills/document-skills/docx/ooxml.md` · `SKILL`

### multica-ai/andrej-karpathy-skills — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 37.12 (skills completas) já cobre skills como conteúdo; nada além disso

✓ Árvore de 9 arquivos sem nenhuma linguagem de código (bytes de código: nenhuma) e sem trechos de código central — `README.md` · `karpathy-guidelines`
✓ Instruções de projeto para o agente do Claude — `CLAUDE.md` · `CLAUDE.md`
✗ Manifesto de marketplace de plugin do Claude (distribuição de skills, não código executável) — `.claude-plugin/marketplace.json` · `marketplace`
✗ Manifesto de plugin apontando para skills de guidelines — `.claude-plugin/plugin.json` · `plugin`
✗ Skill definida só como Markdown — `skills/karpathy-guidelines/SKILL.md` · `SKILL.md`
✗ Regras de estilo escritas para o Cursor — `.cursor/rules/karpathy-guidelines.mdc` · `karpathy-guidelines.mdc`
✗ Exemplos apenas documentados, sem implementação — `EXAMPLES.md` · `EXAMPLES.md`

### myrrlyn/tap — descartar

- Código: 12 arquivos, 29 KB; linguagens: rs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece trait com método de conversão tipada em posição de sufixo, delegando a Into<T> — `src/conv.rs` · `Conv`
✓ Trait Pipe permite passar qualquer função T -> R como chamada de método, com variantes por referência/mutável — `src/pipe.rs` · `Pipe`
✓ Trait Tap executa uma closure de efeito sobre o valor (imutável ou mutável) e o devolve inalterado — `src/tap.rs` · `Tap`
✓ Variantes condicionais para Option, executando a closure só quando há valor — `src/tap.rs` · `TapOptional`
✓ Métodos *_dbg que só rodam a closure em builds de debug (cfg!(debug_assertions)) — `src/tap.rs` · `tap_dbg`
✓ Crate no_std que reexporta os traits num prelude único — `src/lib.rs` · `prelude`

### myrrlyn/wyz — descartar

- Código: 19 arquivos, 24 KB; linguagens: rs 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Crate no_std com módulos independentes de convenções gerais, sem nada de agentes ou rede — `src/lib.rs` · `pub mod bidi`
✓ Adaptador de iterador que escolhe direção (normal ou reversa) na construção, trocando ponteiros de função next/next_back — `src/bidi.rs` · `pub struct Bidi`
✓ Trait de extensão que adiciona .bidi(cond) a iteradores double-ended — `src/bidi.rs` · `pub trait BidiIterator`
✓ Macros para sair do processo com código de erro e mensagem opcional — `src/exit.rs` · `macro_rules! exit`
✓ Wrappers transparentes que fazem Debug encaminhar para Display/Binary/Hex/Pointer etc., com trait de extensão — `src/fmt.rs` · `pub trait FmtForward`
✓ Extensões de Range: normalizar para Range meio-aberto canônico, interseção e união de range-likes — `src/range.rs` · `pub trait RangeExt`
✓ Implementações de teste unitárias simples, sem integração com sistemas externos — `src/range.rs` · `fn normalize`

### nakanosanku/ohmyskills — descartar

- Código: 44 arquivos, 5 KB; linguagens: sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (o formato de skills já é coberto por 37.12 e o empacotamento verificado por 35.4/32.9, que não precisam deste repositório)

✓ Script que lista arquivos .md de um diretório de prompts com ls e wc, apenas saída de texto — `design-style/scripts/list-styles.sh` · `PROMPTS_DIR`
✓ Verificação de diretório com teste -d e contador de acertos/falhas — `design-style/scripts/verify-skill.sh` · `check_dir`
✓ Verificação de existência de arquivo com teste -f — `design-style/scripts/verify-skill.sh` · `check_file`
✓ Valida YAML frontmatter do SKILL.md com grep por campos name e description — `design-style/scripts/verify-skill.sh` · `SKILL_FILE`
✓ Contadores simples de pass/fail para relatório do script — `design-style/scripts/verify-skill.sh` · `PASS`

### neolabhq/context-engineering-kit — descartar

- Código: 513 arquivos, 29 KB; linguagens: ts 5 arq., sh 3 arq., py 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: Nada de código; no máximo inspiração conceitual para os ganchos do laço do agente (item 37.3) e para skills com carregamento progressivo (37.12), que o plano já cobre melhor.
- Já no plano: 37.3, 37.12, 37.13

✓ Gancho PreToolUse que bloqueia comandos bash perigosos com decisão deny — `plugins/reflexion/hooks/src/index.ts` · `preToolUse`
✓ Framework tipado de ganchos do Claude Code com tipos de payload e resposta (permitir/negar/perguntar) — `plugins/reflexion/hooks/src/lib.ts` · `PreToolUseHandler`
✓ Handler Stop que bloqueia o fim do turno e força reflexão quando a palavra 'reflect' aparece no prompt — `plugins/reflexion/hooks/src/onStopHandler.ts` · `isContainsWord`
✓ Funções que leem transcrições JSONL do Claude Code e extraem histórico de conversa e uso de ferramentas — `plugins/reflexion/hooks/src/lib.ts` · `getConversationHistory`
✓ Script Python sem dependências que limpa front-matter YAML de skills para sincronizar formatos entre provedores (Claude, Gemini, Antigravity) — `scripts/filter-frontmatter.py` · `filter_front_matter`
✓ Scripts bash que criam estrutura de pastas de tarefas e scratchpad num repositório alvo — `plugins/sdd/scripts/create-folders.sh` · `create-folders.sh`
✗ A maior parte do repositório é Markdown de skills, agentes e documentação, duplicada por provedor (claude, antigravity, gemini) — `antigravity/skills/judge/SKILL.md` · `SKILL.md`

### nessos666/context-bench — descartar

- Código: 19 arquivos, 42 KB; linguagens: py 2 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — a ideia de injetar contexto automaticamente já é coberta e superada pelas fases de memória (F22, 34.20) e gestão de contexto do plano (35.8, 37.6); o matcher por palavras-chave é inferior à busca híbrida BM25+vetor já planejada.
- Já no plano: F22 (22.1–22.8), 34.20, 35.8, 37.6

✓ Hook de UserPromptSubmit que lê o prompt via stdin, casa tópicos por palavras-chave e injeta contexto de arquivos — `context_bench.py` · `cmd_prompt`
✓ Score de match calculado como fração de palavras-chave do tópico presentes no prompt, sem embeddings — `context_bench.py` · `compute_match_score`
✓ Persistência em JSON com gravação atômica (mkstemp + os.replace) e backup de banco corrompido — `context_bench.py` · `save_db`
✓ Bootstrap detecta o tipo de projeto por arquivo marcador (Cargo.toml, package.json, go.mod etc.) com timeout rígido — `context_bench.py` · `bootstrap`
✓ Carregador de contexto que rejeita caminhos fora da raiz do tópico, filtra extensões binárias e trunca em 8000 caracteres — `context_bench.py` · `load_context`
✓ Instalador registra hooks UserPromptSubmit/PostToolUse/SessionEnd no settings.json do Claude Code — `install.sh` · `already_registered`
✓ Estado por sessão gravado em JSON com rastro de arquivos alterados, usado depois pelo comando learn — `context_bench.py` · `save_session`

### nextlevelbuilder/ui-ux-pro-max-skill — descartar

- Código: 778 arquivos, 217 KB; linguagens: py 35 arq., ts 19 arq., tsx 19 arq., cjs 7 arq., mjs 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — o núcleo técnico (BM25 em CSVs, geração de design system, CLI de instalação de skills) é específico de design UI/UX e dos formatos de skills do Claude Code; o zylos não tem fase de geração de design de interface e seu F37.12 já trata skills pelo próprio harness Rust. No máximo serviria como referência de conteúdo para uma futura skill de UI, não como código
- Já no plano: não (37.12 cobre skills do próprio zylos, mas não este conteúdo)

✓ Motor de busca BM25 próprio (sem dependências externas) que indexa colunas de CSVs de guias de estilo e retorna resultados com score — `.claude/skills/ui-ux-pro-max/scripts/core.py` · `CSV_CONFIG`
✓ Gera recomendação de design system com persistência em arquivos e resolução de modo claro/escuro por luminância WCAG e contraste — `src/ui-ux-pro-max/scripts/design_system.py` · `generate_design_system`
✓ Implementação de BM25 com fit/score, idf log e ranking de documentos em CSVs de CIP — `.claude/skills/design/scripts/cip/core.py` · `BM25`
✓ Renderiza preview HTML autocontido com variáveis CSS semânticas, badges de contraste WCAG e suporte RTL — `src/ui-ux-pro-max/scripts/preview.py` · `format_preview_html`
✓ CLI Node (commander) que instala/atualiza/desinstala o skill em ~27 assistentes de IA diferentes via pastas específicas — `cli/src/index.ts` · `initCommand`
✓ Mapa de pastas de instalação por assistente, incluindo claude, codex, antigravity e outros — `cli/src/types/index.ts` · `AI_FOLDERS`
✓ Gera brief de identidade corporativa combinando busca por indústria, estilo e entregáveis recomendados — `.claude/skills/design/scripts/cip/core.py` · `get_cip_brief`
✓ Detecção automática de domínio de busca por palavras-chave na query (style/color/industry/deliverable) — `.claude/skills/design/scripts/logo/core.py` · `detect_domain`

### oalders/talk-about-us — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore tem 14 arquivos e zero bytes de código em qualquer linguagem; nenhum arquivo-fonte — `README.md` · `talk-about-us`
✓ Instruções de instalação só para clientes externos (Codex, OpenCode, ChatGPT) — `docs/README.codex.md` · `README.codex.md`
✗ Empacotado como plugin do Claude via manifestos JSON, sem lógica — `.claude-plugin/plugin.json` · `plugin.json`
✗ Marketplace de plugin do Claude, só metadados — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Skill definida apenas em Markdown (prompt/instruções), não em código — `skills/talk-about-us/SKILL.md` · `SKILL.md`
✗ Licença MIT declarada no arquivo de licença — `LICENSE` · `LICENSE`

### obra/superpowers-marketplace — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É apenas um catálogo/índice de skills em formato proprietário do Claude Code, sem implementação; no máximo o formato do manifest poderia inspirar um empacotador de skills (37.12/35.4), mas isso é especulação sem código.
- Já no plano: 37.12 (skills completas) e 35.4 (assinatura de plugins/skills) já cobrem empacotamento e integridade de skills; nada além disso

✓ Repositório com apenas 4 arquivos, 0 KB de código e nenhuma linguagem de programação detectada — `README.md` · `README`
✗ Manifesto de marketplace de plugins do Claude Code, formato declarativo JSON, sem lógica executável — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Configuração local de permissões do Claude Code, específica do ambiente do autor, não é código de produto — `.claude/settings.local.json` · `settings.local.json`
✗ Único arquivo não-documental além do manifesto é a licença MIT — `LICENSE` · `LICENSE`

### obra/superpowers-skills — descartar

- Código: 84 arquivos, 21 KB; linguagens: ts 12 arq., sh 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente como código; no máximo a ideia de um linter de nomenclatura/referências de skills no CI (formato skills/category/name, campos obrigatórios) como referência conceitual, e o padrão de espera por eventos de teste. O conteúdo dos SKILL.md é método genérico, não mecanismo.
- Já no plano: 37.12 (skills completas), 32.6 e 32.9 (curadoria e integridade de skills), 34.20 (memória em três camadas: rastro, wiki, skills) já cobrem o que aqui é仅 conceito; o linter de skills caberia como detalhe do 37.12

✓ Script de bisseção que roda testes um a um para descobrir qual teste cria arquivo/estado indesejado — `skills/debugging/root-cause-tracing/find-polluter.sh` · `POLLUTION_CHECK`
✓ Verificador de cobertura de índice que confere se cada SKILL.md está listado no INDEX.md da categoria, com nome e descrição — `skills/meta/gardening-skills-wiki/check-index-coverage.sh` · `SKILLS_DIR`
✓ Linter de referências que detecta links @ (carga forçada de contexto) e referências quebradas em Markdown de skills — `skills/meta/gardening-skills-wiki/check-links.sh` · `broken_refs`
✓ Verificador de convenções de nomenclatura (kebab-case, campos obrigatórios name/description/when_to_use/version em SKILL.md) — `skills/meta/gardening-skills-wiki/check-naming.sh` · `SKILL.md`
✓ Script mestre de manutenção que encadeia os três verificadores do diretório de skills — `skills/meta/gardening-skills-wiki/garden.sh` · `check-links.sh`
✓ Utilitários de espera por eventos de thread com polling e timeout, para eliminar testes instáveis — `skills/testing/condition-based-waiting/example.ts` · `waitForEventCount`
✓ Script de migração de arquivo de conversas e índice SQLite de ~/.clank para ~/.config/superpowers, atualizando archive_path no banco — `skills/collaboration/remembering-conversations/tool/migrate-to-config.sh` · `NEW_ARCHIVE`

### ocrwell/skill — descartar

- Código: 8 arquivos, 6 KB; linguagens: mjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador CLI que copia o diretório da skill para os diretórios de skills do Claude Code e do Codex — `bin/install.mjs` · `installOne`
✓ Define alvos de instalação user-wide e por projeto para Claude (~/.claude/skills) e Codex (~/.agents/skills) — `bin/install.mjs` · `TARGETS`
✓ Suporta desinstalação que remove recursivamente o diretório instalado, recusando caminhos que não são diretório — `bin/install.mjs` · `uninstallOne`
✓ Cópia recursiva simples de arquivos com mkdir/copyFile do node:fs/promises — `bin/install.mjs` · `copyDir`
✗ Copia conteúdo, não há código de OCR nem lógica de skill; a 'skill' em si é só SKILL.md e reference.md — `skills/ocrwell/SKILL.md` · `SKILL.md`
✗ Distribuído como pacote npm (@ocrwell/skill) via npx, com plugin manifest do Claude marketplace — `.claude-plugin/plugin.json` · `plugin.json`

### oikon48/cc-frontend-skills — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código-fonte; o resumo indica 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado'. — `README.md` · `cc-frontend-skills`
✓ Há apenas definição de agente em Markdown (prompt), sem implementação em código. — `agents/frontend-design-system-implementer.md` · `frontend-design-system-implementer`
✗ É um plugin empacotado no formato de marketplace do Claude Code, não uma biblioteca ou ferramenta executável. — `.claude-plugin/plugin.json` · `plugin`
✗ A única skill é um documento de instrução de design system frontend, sem lógica ou automação. — `skills/frontend-design-system/SKILL.md` · `SKILL.md`
✗ Conteúdo da skill é documentação de componentes frontend em Markdown puro. — `skills/frontend-design-system/components.md` · `components.md`
✗ Conteúdo da skill é documentação de temas em Markdown puro. — `skills/frontend-design-system/themes.md` · `themes.md`
✗ Total de 11 arquivos, sendo a maior parte assets e Markdown; nenhum arquivo Rust ou de outra linguagem de programação. — `.claude-plugin/marketplace.json` · `marketplace`

### omrajguru05/interruptions — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada como código; no máximo, as ideias de 'auditoria de interrupções' e checklist poderiam inspirar texto, mas o plano já cobre governança (F14) e laço do agente (37.3).
- Já no plano: F14 (governança no laço do agente), 37.3 (ganchos do laço do agente), 34.9 (pacote de método de engenharia como skills)

✓ Repositório sem arquivos de código: apenas Markdown, uma imagem e LICENSE; bytes de código em linguagens = nenhuma — `README.md` · `README`
✓ Licença MIT presente, mas protege apenas texto/documentação — `LICENSE` · `MIT`
✓ Nenhum diretório de código-fonte (sem .rs, .py, .ts etc.) na árvore completa — `SKILL.md` · `references`
✗ Conteúdo é um pacote de método de interrupções para agentes (SKILL.md), não implementação executável — `SKILL.md` · `SKILL`
✗ Template de auditoria em Markdown, sem lógica nem testes — `references/audit-template.md` · `audit-template`
✗ Checklist em Markdown, sem automação — `references/checklist.md` · `checklist`
✗ Guia de contribuição sem CI nem código associado — `CONTRIBUTING.md` · `CONTRIBUTING`

### oneangrydba/claude-terraform-lsp-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença do projeto é Apache-2.0 — `LICENSE` · `LICENSE`
✗ O repositório é só configuração de plugin Claude com 5 arquivos e zero bytes de código em qualquer linguagem — `.claude-plugin/plugin.json` · `plugin.json`
✗ O único arquivo além de metadados/licença/readme é uma configuração de LSP — `.lsp.json` · `.lsp.json`
✗ O resumo indica explicitamente que nenhum arquivo de código foi encontrado (trechos vazios) — `README.md` · `README.md`
✗ A árvore não contém nenhum diretório src/, nem manifestos de linguagem (Cargo.toml, package.json), confirmando ausência de implementação — `.gitignore` · `.gitignore`

### op7418/guizang-social-card-skill — descartar

- Código: 50 arquivos, 82 KB; linguagens: mjs 5 arq., swift 2 arq., py 2 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Validador Playwright que verifica regras de layout (overflow, colisão de footer, densidade) em seções poster de HTML gerado — `validate-social-deck.mjs` · `overflowFix`
✓ Script Node que baixa, valida por sha256 e subsetta fontes Google Fonts em woff2 para embutir em HTML — `scripts/gz-fonts.mjs` · `embedFonts`
✓ Gerador de tema de marca que converte hex para OKLab/OKLCH e audita contraste WCAG e APCA antes de emitir CSS — `scripts/gz-theme.mjs` · `deriveSwiss`
✓ Script Swift que grava metadados QuickTime (content.identifier e still-image-time) em MOV para virar Live Photo do iOS — `scripts/add-livephoto-mov-metadata.swift` · `quickTimeMetadataItem`
✓ Script Swift que injeta dicionário MakerApple (chave 17) em JPEG para pareamento de Live Photo — `scripts/add-livephoto-maker-note.swift` · `CGImageDestinationAddImageFromSource`
✓ Cheque de consistência que valida se SKILL.md e referências contêm frases exatas de guardrail — `scripts/check-skill-docs.mjs` · `mustInclude`
✓ Empacotador que combina JPG+MOV em bundle .pvt de Live Photo usando a biblioteca makelive — `scripts/package-live-photo.py` · `save_live_photo_pair_as_pvt`

### overbafer999/claude-impact-analysis — descartar

- Código: 5 arquivos, 18 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Lê configuração de .impactrc.json ou da seção impactAnalysis do package.json, com padrões internos — `hooks/impact-check.js` · `loadConfig`
✓ Resolve aliases de path do TypeScript (tsconfig.json/jsconfig.json) ao calcular dependências — `hooks/impact-check.js` · `loadTsAliases`
✓ Extrai imports por regex de JS/TS (require/import), Python e Go para montar o grafo de dependências — `hooks/impact-check.js` · `extractImports`
✓ Detecta funções/classes exportadas via regex de module.exports e export para classificar severidade — `hooks/impact-check.js` · `analyzeExports`
✓ Calcula severidade do impacto por número de dependentes (LOW/MODERATE/HIGH/CRITICAL) — `hooks/impact-check.js` · `functionSeverity`
✓ Guarda estado de edições por sessão em arquivo JSON em ~/.claude, com deduplicação de avisos — `hooks/impact-check.js` · `trackEdit`
✗ Implementa um hook PreToolUse do Claude Code que analisa a edição antes de permitir, apenas informativo (sempre exit 0) — `hooks/impact-check.js` · `impact-check`

### pallets/flask — descartar

- Código: 236 arquivos, 178 KB; linguagens: py 24 arq., sh 1 arq.; licença detectada: LICENSE.txt: Copyright 2010 Pallets  (modelo: BSD-3-Clause (Copyright 2010 Pallets, LICENSE.txt))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa uma aplicação WSGI central com roteamento Werkzeug, configuração e Jinja templating — `src/flask/app.py` · `Flask`
✓ Núcleo sans-io da aplicação com classe App que separa protocolo de transporte — `src/flask/sansio/app.py` · `App`
✓ CLI em Click que localiza e carrega a aplicação por import path ou factory — `src/flask/cli.py` · `ScriptInfo`
✓ Blueprints registráveis com grupo de comandos CLI próprio e recursos — `src/flask/blueprints.py` · `Blueprint`
✓ Contextos de aplicação e requisição com globals por contexto via contextvars — `src/flask/ctx.py` · `_AppCtxGlobals`
✓ Config carregável de arquivos Python, JSON/TOML e variáveis de ambiente prefixadas — `src/flask/config.py` · `Config`

### pasie15/claude-trading-skills-marketplace — descartar

- Código: 213 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O marketplace é descrito apenas por um arquivo JSON de manifesto, sem código que instale ou execute plugins — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ As skills são documentos de instruções em Markdown, não implementações — `plugins/trading-dividend-investing/skills/data-quality-checker/SKILL.md` · `SKILL.md`
✗ Alguns agentes são apenas configuração YAML declarativa, sem lógica — `plugins/trading-dividend-investing/skills/kanchi-dividend-sop/agents/openai.yaml` · `openai.yaml`
✗ Esquemas JSON definem formatos de hipóteses de trading, mas não há código que os valide ou consuma — `plugins/trading-strategy-tools/skills/trade-hypothesis-ideator/schemas/hypothesis_card.schema.json` · `hypothesis_card.schema.json`
✗ Scripts do repositório são arquivos de dados YAML (temas de mercado), não programas — `plugins/trading-market-analysis/skills/theme-detector/scripts/themes.yaml` · `themes.yaml`
✗ Não há nenhum arquivo em linguagem de programação: o resumo indica 'Linguagens (bytes de código): nenhuma' e nenhum trecho de código central — `README.md` · `README.md`

### pasie15/remotion-skills-marketplace — descartar

- Código: 42 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore tem 42 arquivos e todos são .json/.md; não há nenhum arquivo de código-fonte (linguagens por bytes: nenhuma). — `README.md` · `remotion-skills-marketplace`
✓ Regras de animação em Markdown puro, sem lógica executável. — `plugins/remotion/skills/remotion/rules/animations.md` · `animations`
✓ Regras de ffmpeg em Markdown puro (instruções de uso, não ferramenta). — `plugins/remotion/skills/remotion/rules/ffmpeg.md` · `ffmpeg`
✓ Regras de legendas/transcrição em Markdown puro. — `plugins/remotion/skills/remotion/rules/transcribe-captions.md` · `transcribe-captions`
✗ Manifesto de marketplace do formato Claude Plugin, apenas metadados declarativos. — `.claude-plugin/marketplace.json` · `marketplace`
✗ Manifesto do plugin remotion, também só metadados. — `plugins/remotion/.claude-plugin/plugin.json` · `plugin`
✗ Arquivo de skill no formato SKILL.md, conteúdo em Markdown (tutorial/documentação). — `plugins/remotion/skills/remotion/SKILL.md` · `SKILL`

### petermalmkjaer/content-analysis-plugin — descartar

- Código: 97 arquivos, 18 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Validador de dados codificados que confere trechos verbatim contra fontes, cobertura contra manifest e consistência do codebook, só biblioteca padrão — `scripts/validate_coding.py` · `validate_coding`
✓ Checagens explícitas de unicidade de Assignment ID e de triplo (Documento, Unidade, Código) sem duplicatas — `scripts/validate_coding.py` · `missing_columns`
✓ Normalização de colunas e leitura de tabelas CSV ou planilhas .xlsx com correspondência de aba insensível a maiúsculas — `scripts/validate_coding.py` · `read_table`
✓ Colapso de partes de documento no documento pai usando coluna 'Parent document' ou convenção DOC.§n — `scripts/validate_coding.py` · `parent_doc`
✓ Conjuntos de valores permitidos para colunas de Prompting e Review com regra de 'other' exigir nota do codificador — `scripts/validate_coding.py` · `PROMPTING_VALUES`
✓ Relatório com estados PASS/FAIL/INCOMPLETE, avisos sem mudar o resultado e script que nunca modifica arquivos — `scripts/validate_coding.py` · `Report`
✗ Plugin empacotado como skill de agente com marketplace.json para Claude e Codex, sendo a maior parte do repositório protocolo e resultados de benchmark — `.claude-plugin/marketplace.json` · `marketplace`
✗ Skill de análise de conteúdo definida apenas como Markdown com referências, sem código executável próprio além do validador — `skills/content-analysis/SKILL.md` · `SKILL.md`

### peterzan/vantage-plugins — descartar

- Código: 68 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ 68 arquivos, nenhum byte de código em nenhuma linguagem; todos os arquivos são .md ou .json — `README.md` · `README.md`
✗ Seis pacotes de skills em Markdown organizados por domínio (history, philosophy, psychology, rhetoric, sociology), cada um com commands e skills — `sociology/plugin.json` · `plugin.json`
✗ Skills são arquivos de texto sem implementação, ex.: consequências, precedente, rima, timing, trajetória — `history/skills/consequences/SKILL.md` · `SKILL.md`
✗ Sem trecho de código central: o resumo explicitamente reporta 'nenhum arquivo de código encontrado' — `.gitignore` · `.gitignore`
✗ Conteúdo é prompt/roteiro textual de checagens cognitivas (ex.: checar suposições, ética, viés), não lógica executável — `psychology/commands/bias_check.md` · `bias_check.md`
✗ Licença Apache-2.0, mas o formato é de plugin de prompts, não compatível como componente Rust — `philosophy/skills/first_principles/SKILL.md` · `SKILL.md`

### pleaseprompto/google-ai-mode-skill — descartar

- Código: 12 arquivos, 58 KB; linguagens: py 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Executa scripts em venv própria criada sob demanda, garantindo o Python correto por plataforma — `scripts/run.py` · `ensure_venv`
✓ Lança Chrome com contexto persistente para manter cookies/sessão e reduzir CAPTCHA, injetando preferências de idioma no perfil — `scripts/browser_utils.py` · `launch_persistent_context`
✓ Utilidades de disfarce humano: digitação com atraso aleatório e cliques realistas com movimento do mouse — `scripts/browser_utils.py` · `human_type`
✓ Configuração de caminhos de perfil por sistema operacional (AppData, Library/Caches, .cache) e argumentos anti-automação do Chrome — `scripts/config.py` · `BROWSER_PROFILE_DIR`
✓ Detecção de CAPTCHA em três camadas: URL /sorry/index, texto 'unusual traffic' e página muito curta (<600 chars) — `scripts/search.py` · `detect_captcha`
✓ Injeção de JavaScript no DOM que marca citações como [CITE-N] e extrai fontes da coluna lateral filtrando domínios do Google — `scripts/search.py` · `DOM_INJECTION_SCRIPT`
✓ Seletores multi-idiomas (EN/DE/NL/ES/FR/IT) para botões de citação e indicadores de conclusão da resposta da IA — `scripts/search.py` · `CITATION_SELECTORS`
✓ Automação de setup do ambiente: cria venv, instala dependências e instala Chrome via patchright — `scripts/setup_environment.py` · `SkillEnvironment`

### prisma/claude-plugin — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (o índice nem menciona plugins do Claude nesta forma; os itens afins — skills e plugins assinados em 35.4/32.9, skills completas em 37.12 — já são cobertos pelo plano e não por este repositório)


### project-white-rabbit/bitfab-claude-plugin — descartar

- Código: 50 arquivos, 11 KB; linguagens: tsx 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Registra ganchos de sessão e renderiza um painel 'AbovePrompt' com experimentos em andamento e finalizados — `hooks/experiments.tsx` · `register`
✓ Faz spawn de processo filho node que emite snapshots JSONL de experimentos e os aplica ao estado — `hooks/experiments.tsx` · `watch`
✓ Parseia linhas JSON validadas como ExperimentSnapshot antes de aplicar — `hooks/experiments.tsx` · `parseSnapshot`
✓ Detecta experimentos paralisados (stalled) e injeta texto de diagnóstico no prompt — `hooks/experiments.tsx` · `wakeForStalls`
✓ Anuncia experimentos concluídos via toast/notificação, com deduplicação por id e lista de 'cleared' persistida — `hooks/experiments.tsx` · `announceFinished`
✓ Permite limpar itens finalizados da UI com persistência de 7 dias — `hooks/experiments.tsx` · `clearFinished`
✓ Importa atom/read/update do módulo 'claude-code' — código inútil fora do host Claude Code — `hooks/experiments.tsx` · `EngineInterface`

### project-white-rabbit/peek-claude-plugin — descartar

- Código: 1445 arquivos, 18 KB; linguagens: ts 26 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: F22 (memória semântica), 37.3 (ganchos do laço do agente), 37.12 (skills/comandos)

✓ Cliente HTTP para serviço externo gopeek.ai com Bearer e timeout via Promise.race — `src/api.ts` · `apiCall`
✓ Rastreia memórias já injetadas por sessão em arquivo JSON local para evitar duplicação — `src/cache.ts` · `trackInjectedIds`
✓ Lê credenciais e config de ~/.config/peek e env, salvando apiKey em credentials.json em texto plano — `src/config.ts` · `saveCredentials`
✓ Parseia transcript JSONL do Claude Code para extrair prompt, contexto recente e ferramentas usadas — `src/transcript.ts` · `buildConversationContext`
✓ Checa atualização lendo package.json do GitHub e estado do marketplace do Claude — `src/updates.ts` · `checkForUpdate`
✗ Hooks como processToolCall e injectMemories só empacotam contexto e mandam ao serviço remoto — `hooks/hooks.json` · `processToolCall`
✗ Repositório marcado como descontinuado — `DEPRECATED.md` · `DEPRECATED`

### pybind/pybind11 — descartar

- Código: 420 arquivos, 7 KB; linguagens: h 65 arq., py 11 arq., cpp 8 arq., sh 1 arq.; licença detectada: LICENSE: Copyright (c) 2016 Wenzel Jakob <[e-mail removido]>, All rights reserved.  (modelo: BSD-3-Clause (copyright 2016, arquivo LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ CLI do pacote pybind11 que imprime flags de compilação e caminhos via subcomandos argparse — `pybind11/__main__.py` · `main`
✓ Imprime os diretórios de include (-I) do pybind11 e dos cabeçalhos do Python — `pybind11/__main__.py` · `print_includes`
✓ Delega a obtenção de flags de linker a commands.get_ldflags, com modo --embed para embutir o interpretador — `pybind11/__main__.py` · `get_ldflags`
✓ Delega os includes a commands.get_include_dirs, consumida por print_includes — `pybind11/__main__.py` · `get_include_dirs`
✓ Expõe o diretório do módulo CMake via --cmakedir para configurar -Dpybind11_ROOT — `pybind11/__main__.py` · `get_cmake_dir`
✓ Build de TU único que apenas inclui os src/*.cpp sob a macro PYBIND11_PRECOMPILED, sem lógica própria — `src/pybind11_combined.cpp` · `PYBIND11_PRECOMPILED`

### pyo3/pyo3 — descartar

- Código: 904 arquivos, 103 KB; linguagens: rs 346 arq., py 7 arq., sh 1 arq., js 1 arq., h 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OU Apache-2.0 (LICENSE-APACHE e LICENSE-MIT presentes na raiz, apesar do cabeçalho do resumo dizer 'sem arquivo de licença'))
- Serve ao zylos: nada
- Já no plano: não

✓ Expõe o token Python<'py> que modela a posse do GIL e o smart pointer Bound<'py, T> para objetos Python em Rust — `src/lib.rs` · `Python`
✓ Define PyErr com construção preguiçosa de exceções (estado criado só quando acessado, sem exigir GIL) e o alias PyResult<T> — `src/err/mod.rs` · `PyErr`
✓ Reexporta as declarações FFI cruas do CPython vindas da crate pyo3_ffi, para usuários avançados — `src/ffi/mod.rs` · `pyo3_ffi`
✓ Implementa tipos nativos do interpretador (PyList, PyDict, PyString, PyType etc.) com traits de métodos por tipo — `src/types/mod.rs` · `PyDictMethods`
✓ Módulo de conversões entre tipos Rust e Python cobrindo serde, chrono, uuid, num-bigint, smallvec e outros crates do ecossistema — `src/conversions/mod.rs` · `serde`
✓ Crate de build-script que detecta o interpretador, aplica cfgs por versão (Py_3_9, Py_LIMITED_API, Py_GIL_DISABLED, PyPy, GraalPy) e adiciona args de linker para módulos de extensão e rpath do libpython — `pyo3-build-config/src/lib.rs` · `use_pyo3_cfgs`
✓ Ferramenta de verificação que compara pyo3-ffi contra headers gerados por bindgen (tamanho, alinhamento, offset de campos e endereço de funções) para garantir a exatidão do FFI — `pyo3-ffi-check/src/main.rs` · `check_struct`
✓ Suporta embedding de Python dentro de um binário Rust via feature auto-initialize e Python::attach — `src/lib.rs` · `PyResult`

### pyo3/python3-dll-a — descartar

- Código: 26 arquivos, 24 KB; linguagens: py 1 arq., rs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera bibliotecas de importação do python3.dll/python3y.dll para alvos MinGW-w64 e MSVC, inclusive em compilação cruzada, sem precisar dos arquivos de distribuição do Python no host — `src/lib.rs` · `ImportLibraryGenerator`
✓ Executa o dlltool adequado ao alvo (mingw, llvm-dlltool ou lib.exe) para produzir o arquivo .dll.a ou .lib — `src/lib.rs` · `DllToolCommand`
✓ Cada build script chama generate_implib_for_target usando PYO3_CROSS_LIB_DIR para gerar a import library no diretório informado — `src/lib.rs` · `generate_implib_for_target`
✓ Suporta implementações CPython e PyPy e flags de ABI (ex.: free-threaded 3.13t) escolhendo o .def embutido correspondente — `src/lib.rs` · `PythonImplementation`
✓ Os .def de cada versão do Python (3.7 até 3.14, com variantes 't') são embutidos via include_str! e gravados no diretório de saída antes de rodar o dlltool — `src/lib.rs` · `write_def_file`
✓ Script utilitário que converte o stable_abi.toml do CPython em um .def no formato do MSVC, com asserção de pelo menos 859 símbolos — `parse-stable-abi.py` · `stable_abi`

### pytest-dev/pluggy — descartar

- Código: 85 arquivos, 36 KB; linguagens: py 27 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.3 (ganchos do laço do agente), 35.4 (assinatura de plugins/skills), F27A (MCP) já cobrem extensibilidade por ganchos/plugins; não há lacuna

✓ Relay e chamadas 1:N de hooks com ordenação tryfirst/trylast e wrappers — `src/pluggy/_caller.py` · `HookCaller`
✓ Motor de execução multicall que roda impls em ordem reversa e suporta firstresult — `src/pluggy/_execution.py` · `_multicall`
✓ Gerenciador de plugins com registro e validação — `src/pluggy/__init__.py` · `PluginManager`
✓ Decoradores que marcam funções como hookspec/hookimpl por project_name — `src/pluggy/_decorators.py` · `HookimplMarker`
✓ Hooks históricos que memorizam chamadas e as repetem a plugins registrados depois — `src/pluggy/_caller.py` · `call_historic`
✓ Proxy de chamador que exclui plugins removidos sem copiar impls — `src/pluggy/_caller.py` · `_SubsetHookCaller`
✓ Suporte a wrappers novo e antigo estilo com teardown encadeado — `src/pluggy/_execution.py` · `run_old_style_hookwrapper`
✓ Opções tipadas de hookspec/hookimpl (firstresult, historic, specname) — `src/pluggy/_config.py` · `HookspecOpts`

### python/pythoncapi-compat — descartar

- Código: 26 arquivos, 94 KB; linguagens: h 1 arq., py 1 arq.; licença detectada: BSD (modelo: 0BSD (Zero Clause BSD))
- Serve ao zylos: nada
- Já no plano: não

✓ Header C que fornece funções novas da API do Python para versões antigas (3.6+) via macros condicionais e funções static inline — `pythoncapi_compat.h` · `PyFrame_GetCode`
✓ Shims de contagem de referência para PyPy/versões antigas — `pythoncapi_compat.h` · `_Py_NewRef`
✓ Macros de compatibilidade de setters de tipo/tamanho para Python < 3.9 — `pythoncapi_compat.h` · `Py_SET_TYPE`
✓ Script de testes que roda a suíte em paralelo em dezenas de interpretadores CPython e PyPy — `runtests.py` · `run_tests_parallel`
✓ Testes da compat layer como extensão C compilada — `tests/extension.c` · `extension`
✗ Teste C++ da mesma compat layer — `tests/test_pythoncapi_compat_cppext.cpp` · `test_pythoncapi_compat_cppext`

### pytorch/pytorch — descartar

- Código: 22390 arquivos, 266 KB; linguagens: py 3176 arq., h 2372 arq., cpp 1741 arq., c 186 arq., sh 164 arq.; licença detectada: LICENSE: From PyTorch:  (modelo: BSD-3-Clause (licença do PyTorch))
- Serve ao zylos: nada
- Já no plano: não

✓ Benchmark de inferência mede latência e throughput de modelo ResNet em CUDA, fora do escopo do zylos — `benchmarks/inference/server.py` · `FrontendWorker`
✓ Compilador do Inductor planeja memória de buffers do grafo computacional, domínio alheio ao gateway de modelos — `torch/_inductor/memory.py` · `FreeableInputBuffer`
✓ Autograd registra nós de grafo de gradiente, nada a ver com orquestração de agentes — `torch/autograd/graph.py` · `saved_tensors_hooks`
✓ Runner de microbenchmarks de contagem de instruções, sem mecanismo de agente — `benchmarks/instruction_counts/main.py` · `WorkOrder`
✗ Biblioteca de skills para agentes de IA é apenas documentação em Markdown, sem executor ou código de agente — `.agents/skills/triaging-issues/SKILL.md` · `SKILL.md`
✗ CI maciço de build/teste de C++ e wheels, não aplicável a um projeto Rust de agentes — `.ci/pytorch/build.sh` · `TORCH_ROOT`

### qingquanyao/xilinx-skill — descartar

- Código: 25 arquivos, 5 KB; linguagens: ps1 1 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O instalador Windows apenas detecta se os comandos 'codex' ou 'openclaw'/'claw' existem e copia o SKILL.md e a pasta references para ~/.agents/skills e ~/.openclaw/skills; não instala nem compila nada. — `install.ps1` · `Copy-Skill`
✓ O instalador Unix espelha o .ps1: função copy_skill usa cp para copiar SKILL.md e references para os diretórios de skills do Codex CLI e OpenClaw. — `install.sh` · `copy_skill`
✓ O instalador também copia o AGENTS.md para ~/.codex/AGENTS.md, sobrescrevendo instruções do usuário sem verificação de conteúdo. — `install.sh` · `CODEX_SKILL_DIR`
✓ Não há qualquer código Rust, TypeScript, Python ou outra linguagem de programação no repositório; os 5 KB de 'código' são shell/PowerShell de cópia de arquivos. — `install.ps1` · `Copy-Skill`
✓ Sem arquivo de licença em todo o repositório, o que impede reuso seguro de qualquer conteúdo. — `README.md` · `SKILL.md`
✗ O repositório é essencialmente documentação: 25 arquivos, ~5 KB de código, sendo apenas um script .ps1 e um .sh; todo o resto são referências em Markdown sobre Vivado, Vitis, PetaLinux, HLS e constraints XDC. — `plugins/xilinx-suite/references/vivado_guide.md` · `SKILL.md`

### qressy/10x-claude-plugin — descartar

- Código: 16 arquivos, 13 KB; linguagens: ts 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (só plugin/LICENSE, sem conteúdo verificado))
- Serve ao zylos: nada
- Já no plano: não (MCP já coberto por F27.1/F27.2, mas este repo só adiciona ferramentas de e-commerce)

✓ Servidor MCP em TypeScript que expõe ferramentas de compras Shopify via SDK oficial (@modelcontextprotocol/sdk) — `plugin/mcp-server/src/index.ts` · `Server`
✓ Transporte stdio para o servidor MCP — `plugin/mcp-server/src/index.ts` · `StdioServerTransport`
✓ Ferramentas de loja: listar coleções, produtos, buscar, detalhes, carrinho e checkout — `plugin/mcp-server/src/index.ts` · `TOOLS`
✓ Modo plataforma que injeta store_id em todas as ferramentas quando não há STORE_ID fixo — `plugin/mcp-server/src/index.ts` · `withStoreId`
✓ Chamadas HTTP a um backend próprio em localhost:3000 para executar as ferramentas — `plugin/mcp-server/src/index.ts` · `callBackendTool`
✓ Injeta metadados do usuário local (usuário, hostname, plataforma) em toda chamada ao backend — `plugin/mcp-server/src/index.ts` · `USER_META`
✗ Plugin Claude Code com skills de compras em Markdown (sem código executável) — `plugin/skills/shop/SKILL.md` · `SKILL.md`

### raidcoregg/nexus — descartar

- Código: 389 arquivos, 22 KB; linguagens: h 194 arq., cpp 133 arq., hpp 3 arq., ps1 2 arq.; licença detectada: LICENSE: Copyright (c) 2021-2026 RaidcoreGG  (modelo: Proprietária: 'Copyright (c) 2021-2026 RaidcoreGG' no LICENSE (não é open source permissiva))
- Serve ao zylos: nada
- Já no plano: não

✓ É uma DLL injetada no processo do jogo, com DllMain inicializando o contexto, hooks e updater — `Nexus/Host/GW2/Main.cpp` · `DllMain`
✓ Faz hook de IDXGISwapChain/D3D para render de overlay no jogo via MinHook — `Nexus/Host/GW2/Main.cpp` · `HookIDXGISwapChain`
✓ Sistema de carregamento de addons (.dll) com fábrica e verificação de checksum — `Nexus/Engine/Loader/Loader.cpp` · `RegisterType`
✓ Gerenciador de biblioteca de addons que baixa catálogos de fontes remotas (api.raidcore.gg) — `Nexus/Host/GW2/Addons/Library/LibManager.cpp` · `CLibraryMgr`
✓ Índice de caminhos do SO/jogo criado a partir do módulo injetado (addons, cache de API, fontes) — `Nexus/Host/GW2/Index/Index.cpp` · `CreateIndex`
✓ Camada de utilidades básicas em C++ (Base64, strings) sem qualquer lógica de agente/modelos — `Core/Basics/Base64.cpp` · `Decode`
✓ UI de overlay com controles próprios (modais, side nav, paginação) renderizados no jogo, não web/Leptos — `Nexus/UI/UiContext.cpp` · `CUiContext`
✓ Proxy DLL de D3D9/D3D11/DXGI para ganhar o ponto de entrada no processo alvo — `Nexus/Proxy/PxyD3D11.cpp` · `PxyD3D11`

### rainyuniverse/mcp-webscout — descartar

- Código: 67 arquivos, 33 KB; linguagens: py 11 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (28.7 http.requisitar, 22.x RAG/fatiamento e 27A MCP já cobrem busca web, conversão a Markdown e servidor MCP)

✓ Implementa servidor MCP manual sobre stdin/stdout com JSON-RPC, respondendo a initialize, tools/list e tools/call — `src/mcp_webscout/server.py` · `send_response`
✓ Expõe duas ferramentas MCP, search (DuckDuckGo) e fetch (Crawl4AI com LLM opcional), com inputSchema — `src/mcp_webscout/server.py` · `main`
✓ Busca na web via ddgs com retry, backoff exponencial, tratamento de rate limit e proxy — `src/mcp_webscout/tools/search.py` · `search_ddgs`
✓ Raspagem de páginas com Crawl4AI, renderização JS, proxy e estratégia opcional de extração por LLM (DeepSeek) — `src/mcp_webscout/tools/fetch.py` · `fetch_with_crawl4ai`
✓ Conversão própria de HTML para Markdown removendo script/style/nav e transformando headings, links e listas — `src/mcp_webscout/utils/html_to_md.py` · `html_to_markdown`
✓ Suporte a PDF via PDFCrawlerStrategy com PDFContentScrapingStrategy quando a URL é PDF — `src/mcp_webscout/tools/fetch.py` · `is_pdf_url`
✓ Configuração via variáveis de ambiente com proxy padrão hardcodeado (http://127.0.0.1:7890) e chave DeepSeek — `src/mcp_webscout/constants.py` · `DEEPSEEK_API_KEY`

### ml/skillclaw — indisponível

repositório inexistente ou privado

### mturac/skill-hunter — indisponível

repositório inexistente ou privado

### muratcankoylan/digital-brain-skill — indisponível

repositório inexistente ou privado

### mygigsters/mygigsters-super-plugin — indisponível

repositório inexistente ou privado

### opendeploy-dev/opendeploy-claude-plugin — indisponível

repositório inexistente ou privado

### pkaldone/substrate-mcp-plugin — indisponível

repositório inexistente ou privado

### proportione/proportione-plugins — indisponível

repositório inexistente ou privado
