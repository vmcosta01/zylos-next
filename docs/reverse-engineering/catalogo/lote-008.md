# Catálogo — lote 008

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 21 · descartar 23 · indisponível 6 · tempo do lote: 6 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [alibaba/open-code-review](https://github.com/alibaba/open-code-review) | garimpar | Código Go real e denso de revisão por LLM com laço de ferramentas, orçamento de tokens, retomada de sessão e chaves de afinidade de cache; mecanismos pontuais valem garimpo, mas o domínio (revisor de PR) já é coberto pelo F37.17. |
| 2 | [anthropics/claude-for-legal](https://github.com/anthropics/claude-for-legal) | garimpar | Quase tudo é Markdown de skills jurídicas (sem código), mas os poucos scripts reais trazem mecanismos concretos de defesa contra injeção em handoffs entre agentes que valem um garimpo seletivo. |
| 3 | [ashkaan/contextium](https://github.com/ashkaan/contextium) | garimpar | Não é segurança/auditoria: é uma camada de harness para agentes (skills, hooks, checagens pré-commit e instalador idempotente) em TypeScript/bash com código real e testado, mas quase tudo que interessa já está coberto pelo F37 do plano; só merece garimpo de mecanismos pontuais. |
| 4 | [chaseai-yt/grill-me-codex](https://github.com/chaseai-yt/grill-me-codex) | garimpar | Repositório pequeno e em Python, mas o runner tem mecanismos concretos e bem pensados de revisão cruzada entre CLIs de agentes (revisor obrigatoriamente de outro provedor, sandbox read-only, desligamento de MCP na revisão) que enriquecem as fases F37 e 34.11 do plano. |
| 5 | [documindhq/documind](https://github.com/documindhq/documind) | garimpar | Pipeline real de PDF→imagem→markdown via LLM vision (mantendo continuidade entre páginas) e extração estruturada com templates/Zod, JS/TS e dependências nativas pesadas; só vale como referência de abordagem, não como dependência |
| 6 | [elementalsouls/claude-bughunter](https://github.com/elementalsouls/claude-bughunter) | garimpar | Projeto Python/CLI de bug bounty autônomo (não Rust, não agente genérico), mas tem mecanismos concretos e bem testados que o plano não cobre: orquestrador determinístico com escopo em código, ledger de memória com skip de trabalho desperdiçado e extração robusta de JSON de resposta de LLM. |
| 7 | [elusznik/mcp-server-code-execution-mode](https://github.com/elusznik/mcp-server-code-execution-mode) | garimpar | Ponte MCP em Python que executa código do LLM num contêiner Docker/Podman com sandbox persistente, memória e descoberta de servidores MCP — mecanismo concreto e testado, mas em Python e já coberto em grande parte pelo plano. |
| 8 | [fajarhide/omni](https://github.com/fajarhide/omni) | garimpar | Código Rust real e maduro, mas é um destilador de saída/eficiência de tokens com hooks e memória de sessão, não um orquestrador de agentes; vale garimpar só o mecanismo de compressão de contexto, que o plano tangencia mas não cobre por completo. |
| 9 | [hkuds/nanobot](https://github.com/hkuds/nanobot) | garimpar | Código Python real e denso (gateway com lease/ciclo de vida, roteador de comandos em três camadas, memória com journal/cursor/wiki em git), mas é Python não Rust e o plano já cobre a maioria dos mecanismos — vale como referência de design, não como dependência. |
| 10 | [ifixai-ai/ifixai](https://github.com/ifixai-ai/ifixai) | garimpar | Framework Python real e maduro de auditoria/avaliação de agentes de IA (inspeções estruturais B01-B32, juízes cruzados, scorecard ponderado) — não é propaganda; mecanismos de avaliação que o plano do zylos ainda não cobre |
| 11 | [langchain-ai/langsmith-sdk](https://github.com/langchain-ai/langsmith-sdk) | garimpar | SDK cliente de SaaS de tracing sem serventia direta, mas o módulo anonymizer com regras 1:1 portáveis de detecção/redação de segredos é cherry-pick direto para o filtro do 35.7 |
| 12 | [mathews-tom/archex](https://github.com/mathews-tom/archex) | garimpar | Kit Python real de indexação de código (tree-sitter + BM25 + grafo + servidor MCP + hooks de anotação de busca) com mecanismos concretos reaproveitáveis que o plano cobre só parcialmente (F37.18, 34.21). |
| 13 | [opendatalab/mineru](https://github.com/opendatalab/mineru) | garimpar | Código Python real e robusto de biblioteca de documentos (parse, busca FTS, servidor local com UDS/token), mas domínio externo ao núcleo Rust do zylos e parcialmente coberto pelas fases de RAG. |
| 14 | [openweb-org/openweb](https://github.com/openweb-org/openweb) | garimpar | Pipeline real e bem testado (TypeScript, MIT) que captura tráfego/estado do navegador via CDP e compila sites sem API em adaptadores/OpenAPI executáveis — mecanismo concreto que cobre o item 34.6 do plano, mas em JS, não Rust, e com escopo bem maior. |
| 15 | [parsehawk/parsehawk](https://github.com/parsehawk/parsehawk) | garimpar | Código real e maduro de parsing de documentos (PDF/imagem→Markdown) e extração estruturada local, mas em Python/FastAPI — só serve de referência de design para o zylos, não de código reaproveitável. |
| 16 | [rmusser01/tldw_server](https://github.com/rmusser01/tldw_server) | garimpar | Código Python/TS real e extenso (ingestão de mídia, chunking, MCP, ACP, RBAC multi-tenant), mas quase tudo que interessa ao zylos já está coberto pelo plano; licença customizada exigiria revisão antes de copiar. |
| 17 | [semgrep/semgrep](https://github.com/semgrep/semgrep) | garimpar | Scanner SAST em Python/OCaml sem relação com o núcleo de agentes do zylos, mas com mecanismos pontuais e concretos de segurança no servidor MCP e de validação de caminhos que valem um garimpo. |
| 18 | [steipete/oracle](https://github.com/steipete/oracle) | garimpar | Código TypeScript real e maduro, mas domínio é consultor single-shot via API/navegador ChatGPT; só mecanismos pontuais (fila de admissão, sanitização de config de projeto não confiável, health com capacidades) valem garimpo, o grosso já está coberto pelo plano. |
| 19 | [usestrix/strix](https://github.com/usestrix/strix) | garimpar | Produto maduro de pentest multiagente em Python/Go, não Rust; o valor para o zylos está em mecanismos pontuais (aprovação, execução orçada, protocolo IPC do TUI), não no port direto. |
| 20 | [yamadashy/repomix](https://github.com/yamadashy/repomix) | garimpar | Ferramenta TypeScript madura de empacotar repositórios para IA, com segurança, contagem de tokens, tree-sitter e servidor MCP; mecanismos concretos reaproveitáveis que o plano não cobre explicitamente. |
| 21 | [zilliztech/gptcache](https://github.com/zilliztech/gptcache) | garimpar | Biblioteca Python real de cache semântico de respostas LLM (embedding + busca vetorial + avaliação de similaridade) com código maduro e testado, mas em Python e não traz mecanismo que o plano zylos não cubra melhor no F22 (RAG híbrido local) e 25.2 (eficiência de tokens). |
| 22 | [abjur/cnjmlbook](https://github.com/abjur/cnjmlbook) | descartar | Livro bookdown em R Markdown sobre ML no CNJ, sem código reutilizável e sem relação com agentes de IA em Rust; o veredito antigo 'cherry-pick' não se sustenta. |
| 23 | [aiptimizer/turboocr](https://github.com/aiptimizer/turboocr) | descartar | Stack C++/CUDA completo de OCR servido (PaddleOCR/TRT/VLM) sem relação com os mecanismos Rust do zylos; no máximo viraria serviço externo de ingestão, e o código em si não é reaproveitável no projeto. |
| 24 | [alexaandru/go-sitter-forest](https://github.com/alexaandru/go-sitter-forest) | descartar | É um espelho massivo de gramas tree-sitter em Go/C para neovim, sem mecanismo de agente reaproveitável ao plano do zylos. |
| 25 | [bradautomates/claude-video](https://github.com/bradautomates/claude-video) | descartar | Skill Python de plugin do Claude Code para assistir/transcrever vídeos (yt-dlp + ffmpeg + Gemini/Whisper); é ferramenta de empacotamento de skill, não mecanismo de agente em Rust reaproveitável pelo zylos. |
| 26 | [cactus-compute/needle](https://github.com/cactus-compute/needle) | descartar | Não há código algum: o repositório contém apenas um README.md, sem arquivos, símbolos ou licença. |
| 27 | [circles-post/schema](https://github.com/circles-post/schema) | descartar | Python científico acadêmico (benchmark de QA biomédico, grafo PubMed, detecção de alucinação) sem licença e sem relação com segurança/auditoria ou com o Rust do zylos. |
| 28 | [comet-ml/opik](https://github.com/comet-ml/opik) | descartar | É uma plataforma de observabilidade/avaliação de LLM em Python/TS/Java (SaaS com ClickHouse), não segurança/auditoria; os mecanismos concretos (SDK de tracing, OAuth MCP, genui) ou já têm equivalente no plano ou não servem ao núcleo Rust do zylos. |
| 29 | [duixcom/duix-avatar](https://github.com/duixcom/duix-avatar) | descartar | É apenas um cliente Electron/Vue (shell de desktop) para rodar avatares digitais da DUIX: nenhum motor de IA, gateway, agente ou mecanismo reaproveitável em Rust; licença proprietária comunitária. |
| 30 | [hkuds/clawwork](https://github.com/hkuds/clawwork) | descartar | Simulação econômica/benchmark acadêmico em Python (agents que 'sobrevivem' gastando tokens em tarefas GDPVal) com React dashboard; nada mecanicamente reaproveitável para o zylos, que já cobre rastreio de custo e aprovações. |
| 31 | [jjesusfilho/repotese](https://github.com/jjesusfilho/repotese) | descartar | Não há código real: é um projeto R de análise de dados jurídicos (Rmd, gráficos e tabelas) sem funções reaproveitáveis para o zylos. |
| 32 | [jjesusfilho/stf](https://github.com/jjesusfilho/stf) | descartar | Pacote R para raspagem de dados do STF, sem código Rust nem mecanismo reaproveitável ao zylos; o resumo não traz trechos de código real (nenhum arquivo de código com conteúdo). |
| 33 | [joseluizn/extrator](https://github.com/joseluizn/extrator) | descartar | Extrator de citações de precedentes STF/STJ em Python 2, sem relação com agentes de IA, gateways ou qualquer mecanismo do plano zylos. |
| 34 | [joshdata/pdf-diff](https://github.com/joshdata/pdf-diff) | descartar | Ferramenta CLI Python de diff visual entre dois PDFs via pdftotext/poppler; nada ver sobre agentes, OCR de visão, memória ou qualquer mecanismo reaproveitável ao zylos. |
| 35 | [luneo7/authenticator-icpbrasil-keycloak](https://github.com/luneo7/authenticator-icpbrasil-keycloak) | descartar | Fork do autenticador x509 do Keycloak adaptado para CPF/CNPJ da ICP-Brasil: SPI Java embutido num servidor de identidade, sem mecanismo reaproveitável no stack Rust do zylos |
| 36 | [momo-personal-assistant/momo-research](https://github.com/momo-personal-assistant/momo-research) | descartar | Não há código algum: é um site/notas de leitura só com Markdown e imagens sobre papers de memória e context engineering, sem mecanismo aproveitável. |
| 37 | [ocrmypdf/ocrmypdf](https://github.com/ocrmypdf/ocrmypdf) | descartar | Código Python maduro de OCR de PDF, domínio alheio ao zylos (Rust, agentes); no máximo viraria binário externo, não código reaproveitável |
| 38 | [outline/outline](https://github.com/outline/outline) | descartar | Wiki de documentos em TypeScript/React (React+ProseMirror+Sequelize), sem agentes de IA nem visão/OCR; nada mecanicamente reaproveitável para um projeto Rust |
| 39 | [owasp/www-project-agentic-skills-top-10](https://github.com/owasp/www-project-agentic-skills-top-10) | descartar | É um projeto de documentação OWASP (site Jekyll, whitepaper, vídeos e slides) com apenas 3 scripts utilitários — nenhum mecanismo de agentes reaproveitável em código. |
| 40 | [steipete/tokentally](https://github.com/steipete/tokentally) | descartar | Biblioteca TypeScript pequena e bem feita de estimativa de custo de tokens, mas o zylos é Rust e o plano já cobre preços, cotas e contabilidade de gasto; nada de mecanismo novo |
| 41 | [tencentcloud/cubesandbox](https://github.com/tencentcloud/cubesandbox) | descartar | Sandbox como serviço em infraestrutura de VM/Firecracker (Go+Rust, escala de datacenter, Postgres/Redis/XFS) — mecanismo real, mas muito além do escopo do zylos, cuja execução de código já tem plano próprio (F17/F32.5) e não depende de hypervisor nem API compatível com E2B. |
| 42 | [vercel-labs/opensrc](https://github.com/vercel-labs/opensrc) | descartar | CLI Rust pequena que só baixa/cacheia código-fonte de pacotes npm/PyPI/crates para dar contexto a agentes; mecanismo útil mas tangencial ao núcleo do zylos e não cobre lacuna de plano. |
| 43 | [yzhangchuck/sentinel](https://github.com/yzhangchuck/sentinel) | descartar | Python/Torch específico de Qwen2 para compressão de contexto via atenção, sem licença e sem encaixe no stack Rust do zylos |
| 44 | [z-lab/dflash](https://github.com/z-lab/dflash) | descartar | Biblioteca Python (PyTorch/MLX) de decodificação especulativa com modelo draft; código real e bem escrito, mas não é Rust e não se encaixa em nenhuma fase do plano do zylos. |
| 45 | [bogdan/auto-qa-generation](https://github.com/bogdan/auto-qa-generation) | indisponível | repositório inexistente ou privado |
| 46 | [ex-pai/personal_ai_infrastructure](https://github.com/ex-pai/personal_ai_infrastructure) | indisponível | repositório inexistente ou privado |
| 47 | [labs/pdfcn](https://github.com/labs/pdfcn) | indisponível | repositório inexistente ou privado |
| 48 | [to/marker](https://github.com/to/marker) | indisponível | repositório inexistente ou privado |
| 49 | [to/surya](https://github.com/to/surya) | indisponível | repositório inexistente ou privado |
| 50 | [tools/stirling-pdf](https://github.com/tools/stirling-pdf) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### alibaba/open-code-review — garimpar

- Código: 1349 arquivos, 156 KB; linguagens: go 226 arq., ts 51 arq., tsx 48 arq., kt 31 arq., js 15 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de implementação para o F37.17 (revisão de código sob pedido) e o 37.7 (cache de prompt com afinidade por sessão): o padrão de orçamento agregado de tokens, a retomada por fingerprint de conteúdo e o runtime_config_sha256 sem segredos são mecanismos concretos e reaproveitáveis. O adaptador ACP stdio deles confirma decisões já tomadas no 27C, não traz nada novo ali.
- Já no plano: F37.17, 37.7, 27C (ACP), parcialmente 34.2 e 35.1 (manifest/recibo de execução)

✓ Laço de uso de ferramentas do LLM vive em runner separado com compressão de memória, realocação e teto agregado de tokens (MaxTokensBudget) que interrompe o despacho — `internal/agent/agent.go` · `MaxTokensBudget`
✓ Revisão de varredura completa resume execuções anteriores por fingerprint SHA-256 de caminho+conteúdo, reaproveitando arquivos já revisados — `internal/scan/agent.go` · `scanItemFingerprint`
✓ Affinity de cache de prompt por conversa/tarefa, refinada por chave de sessão para reaproveitar prefixos nos provedores — `internal/agent/agent.go` · `ContextWithSessionKey`
✓ Estado de execução selado: endpoints de commit congelados antes da execução para entrada imutável (anti-TOCTOU no diff) — `internal/agent/agent.go` · `SealedInput`
✓ Manifest de execução com hash de configuração de runtime que exclui segredos e só guarda host do endpoint — `internal/agent/agent.go` · `RuntimeConfig`
✓ Servidor de visualização local com guarda de Host contra DNS rebinding e cabeçalhos de segurança em camadas, servindo JSONL de sessões — `internal/viewer/server.go` · `securityHeaders`
✓ Loop de orquestração que roda revisão e análise comportamental em goroutines paralelas — `internal/workflow/run.go` · `Run`
✗ Adaptador ACP com transporte stdio multiplataforma (Unix/Windows) e descoberta de conexão, cobrindo ciclo de vida e sessões — `acp/internal/adapter/connection.go` · `connection`

### anthropics/claude-for-legal — garimpar

- Código: 315 arquivos, 28 KB; linguagens: py 3 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os padrões de handoff seguro (intent fechada + allowlist + data-frame + sanitização + auditoria) e o lint de escopo de ferramentas por nível de agente complementam os itens de injeção e permissão nomeada do plano. O formato de cookbook com subagentes declarados em YAML também inspira o item de subagentes declarados em arquivo. O resto (skills jurídicas em Markdown) não serve.
- Já no plano: Parcialmente: 32.1 (marcador de conteúdo não confiável), 35.7 (filtro de dados sensíveis), 34.1 (classificador de risco), 37.13 (subagentes declarados em arquivo) e F31 cobrem a maior parte; sobra só o lint de escopo de toolset por papel e o padrão de handoff auditado

✓ Loop de referência que valida handoffs entre agentes com esquema fechado de intents, allowlist de alvos e log de auditoria em JSONL — `scripts/orchestrate.py` · `extract_handoff`
✓ Envolve texto livre vindo de outro agente num bloco de dados rotulado, com sanitização de caracteres de controle e frases-instrução — `scripts/orchestrate.py` · `frame_handoff`
✓ Templates de prompt renderizados localmente por intent, impedindo que texto não confiável vire prompt de steering do agente alvo — `scripts/orchestrate.py` · `HANDOFF_TEMPLATES`
✓ Lint que garante que o orquestrador não carregue toolsets de MCP, Write nem Slack, mantendo escrita e canais externos nas folhas — `scripts/lint-tool-scope.py` · `_lint_one`
✓ Script de deploy que resolve manifestos agent.yaml, faz upload de skills empacotadas e cria subagentes recursivamente antes do orquestrador — `scripts/deploy-managed-agent.sh` · `create_agent`
✓ Validação de saída de subagente leitor contra output_schema antes do orquestrador consumir — `scripts/validate.py` · `main`
✓ Validação de parâmetros de handoff por intent com jsonschema e padrões slug-shaped contra smuggle de texto — `scripts/orchestrate.py` · `_validate_params`
✓ Teste que roda dry-run de todos os cookbooks e o lint de escopo de ferramentas — `scripts/test-cookbooks.sh` · `fail`

### ashkaan/contextium — garimpar

- Código: 436 arquivos, 215 KB; linguagens: ts 109 arq., sh 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouca coisa: o padrão de skills como scripts verificáveis + hooks de fim de turno e checagens pré-commit já é o F37.3/37.12. Vale garimpar apenas dois mecanismos: (1) a projeção/instalação idempotente de instruções de projeto em múltiplos formatos de ferramenta (37.2), e (2) a checagem de drift de configs de harness com preservação de cópias do usuário.
- Já no plano: 37.2, 37.3, 37.12, 37.13, 23.4, 34.8

✓ Validador de registros de decisão que analisa frontmatter e corpo com máquina de estados própria (exige status, data real e citação datada em registros aceitos), chamado pelo gate antes do push — `templates/agents/checks/check-decision-records.ts` · `parseRecord`
✓ Checagem de drift de symlinks de configuração dos harnesses (Claude/Gemini/Antigravity) que verifica se cada manifest de hooks ainda roteia os guards de PreToolUse, com --fix que preserva cópias deslocadas em .pre-link — `templates/agents/checks/check-harness-config-links.ts` · `relink`
✓ Projeção byte-a-byte do AGENTS.md + rules/*.md para formatos de outras ferramentas (GEMINI.md, .cursor/rules, prompts do Copilot), reproduzindo o comportamento de awk/sed legados para distinguir arquivo gerado intocado de editado pelo usuário — `install-legacy-projection.ts` · `skillField`
✓ Instalador idempotente que atualiza a camada entry-by-entry com manifest de checksums (.contextium-manifest) e remove arquivos legados só se ainda casarem com cksum, preservando dados do usuário — `install.sh` · `migrate_legacy_layout`
✓ Kit QA autônomo com Playwright: detecção de app, descoberta de rotas, screenshots por largura com emulação de ponteiro grosseiro e lookup do URL live no registro do Cloudflare Pages — `templates/agents/skills/qa/scripts/lib.ts` · `qaBrowsers`
✓ Verificador de manifests de integração que checa chaves obrigatórias, formas de acesso (cli/api/ssh/mcp/browser) e coerência entre 'uses' e 'access' antes do commit — `templates/agents/checks/check-integration-manifest.ts` · `isManifestPath`
✓ Skills empacotadas como scripts TS testados (close/implement/qa/debate) com hooks de fim de turno por harness, incluindo fixtures de Stop de Claude, Codex e Grok — `templates/agents/skills/close/scripts/end-of-turn.ts` · `end-of-turn.ts`

### chaseai-yt/grill-me-codex — garimpar

- Código: 29 arquivos, 30 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria de referência para o 37.17 (revisão de código sob pedido) e o 37.1 (zylos cuidando dos próprios PRs): o padrão de revisor obrigatoriamente de outro provedor, o esquema de veredito tipado com regras de coerência e o sandbox read-only com MCP desligado durante a revisão. O snapshot com hash SHA-256 por arquivo também serve como evidência auditável ligada ao livro de evidências (F14.4).
- Já no plano: parcialmente: 37.17 e 37.1 cobrem revisão e PRs próprios; 34.11 cobre conselho multiprovedor; os detalhes de endurecimento de revisão (MCP off, read-only, veredito com coerência) não estão explícitos

✓ Força o revisor a ser o provedor oposto ao host, com erro se coincidirem, e deriva inspetor do builder — `skills/claudex-loop/scripts/runner.py` · `resolve_roles`
✓ Esquema JSON estrito de veredito de revisão (APPROVED/REVISE/BLOCKED) e valida coerência: APPROVED não pode ter findings high/medium, REVISE exige findings, BLOCKED exige limitações — `skills/claudex-loop/scripts/runner.py` · `REVIEW_SCHEMA`
✓ Monta flags de execução segura para revisão do Codex: sandbox read-only, approval never, desligar apps/plugins e desativar servidores MCP nomeados um a um — `skills/claudex-loop/scripts/runner.py` · `command`
✓ Antes da revisão, lista os servidores MCP ativos do Codex e falha fechada se não conseguir enumerá-los — `skills/claudex-loop/scripts/runner.py` · `codex_mcp_servers`
✓ Para revisão do Claude, restringe ferramentas a Read/Glob/Grep com MCP vazio e schema JSON estrito — `skills/claudex-loop/scripts/runner.py` · `cli_prefix`
✓ Gera snapshot determinístico do diff com SHA-256 por arquivo e do diff binário completo, sem renomear e sem stages — `skills/claudex-loop/scripts/runner.py` · `snapshot`
✓ Encerra a árvore de processos no timeout/interrupção (killpg no Unix, taskkill no Windows) e grava stdout/stderr por execução — `skills/claudex-loop/scripts/runner.py` · `execute`
✓ Validador de metadados de skills: frontmatter obrigatório, nome igual à pasta, descrição <=1024 caracteres e verificação de links internos — `scripts/validate.py` · `validate`

### documindhq/documind — garimpar

- Código: 63 arquivos, 23 KB; linguagens: js 21 arq., ts 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias reaproveitáveis são o OCR de correção de orientação por confiança, a continuidade entre páginas no RAG multimodal (item 34.7) e o fatiamento por estrutura de markdown para o F22; o código em si é Node/TS com dependências nativas (Ghostscript, LibreOffice) que conflitam com a escada de executores Rust/WASM do F17.
- Já no plano: F22 (22.4 fatiamento por estrutura, 22.1 embeddings locais), item 34.7 (RAG multimodal com pipeline de figuras/tabelas)

✓ Pipeline converte arquivo para PDF, rasteriza páginas em PNG com pdf2pic e processa com LLM vision usando p-limit para concorrência configurável — `core/src/index.ts` · `documind`
✓ Roteamento de provedor por enum de modelos (OpenAI, Google, Ollama) devolvendo instância de Completion — `core/src/providers/index.ts` · `getModel`
✓ Correção de orientação da página via Tesseract: roda OCR em 4 rotações e escolhe a de maior confiança — `core/src/utils.ts` · `correctImageOrientation`
✓ Continuidade entre páginas: passa a página anterior formatada para o prompt seguinte quando maintainFormat está ativo — `core/src/index.ts` · `processPage`
✓ Extração estruturada com templates JSON de documentos (invoice, bank_statement) e conversão para esquema Zod — `extractor/src/index.js` · `getExtractor`
✓ Fuzzy matching automático de esquema gerado por LLM com limpeza de campos — `extractor/src/autoschema/autogenerateSchema.js` · `autoschema`
✓ Script de instalação que exige dependências nativas externas (Ghostscript, GraphicsMagick, LibreOffice) com sudo apt-get/brew — `core/scripts/install-dependencies.js` · `checkAndInstall`
✓ Contagem de tokens de entrada/saída e tempo de conclusão agregados no resultado — `core/src/types.ts` · `DocumindOutput`

### elementalsouls/claude-bughunter — garimpar

- Código: 423 arquivos, 179 KB; linguagens: py 95 arq., sh 5 arq., ps1 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Três ideias aproveitáveis para o zylos: (1) o padrão de orquestrador determinístico com validação/escopo impostos em código fora do caminho do LLM, aplicável ao F14/F17 (governança e sandbox); (2) o ledger de memória com decisão de skip por classe morta e negativos, que enriquece o F22/F34.20 (memória em camadas e economia de tokens); (3) o extract_json tolerante a fence ausente/truncado, útil para modos sem tool calling nativo (F28.4) e para code mode (F30). O CLI Python em si e o domínio bug bounty não entram.
- Já no plano: parcialmente: F14.3/F14.7 (egress e injeção cobrem parte do gate de escopo), F22.5/F34.20 (memória), F28.4 (modo sem tool calling), F35.8 (contexto em camadas) — mas nada cobre explicitamente skip por classe morta nem extração de JSON tolerante a falha

✓ Orquestrador autônomo com fases recon->rank->map->hunt->validate->report, escopo imposto em código (não no prompt) e auditoria de hosts fora de escopo tocados pelo PoC — `engine/engine.py` · `_scope_audit`
✓ Runner de agente que despacha `claude -p` headless com MCP do Burp, ferramentas permitidas e parsing de resultado em JSON estruturado — `engine/agent.py` · `run_agent`
✓ Extrator robusto de JSON de respostas de LLM: procura fences ```json```, e sem fence varre valores JSON de nível topo pulando blocos truncados sem perder veredictos posteriores — `engine/agent.py` · `extract_json`
✓ Ledger de memória entre execuções que registra achados confirmados e negativos por (host, stack, classe de vuln), e decide pular trabalho provavelmente desperdiçado (classe morta após 5 negativos) — `engine/memory.py` · `skip_decision`
✓ Append-only JSONL com rotação por tamanho, trava de arquivo cross-platform (fcntl/msvcrt) e fsync antes de rename — `engine/memory.py` · `_append`
✓ Importador de escopo de programas de bug bounty (bounty-targets-data, H1/Bugcrowd/Intigriti/YesWeHack) que só vira regra o que é host/wildcard/IP/CIDR inequívoco e falha fechado com seção de revisão manual — `cbh/scope_import.py` · `Program`
✓ Servidor MCP do HackerOne em stdio, stdlib-only, com paginação limitada e proteção contra laço infinito de cursor — `mcp/hackerone/server.py` · `_hacker_pages`
✗ Suíte extensa de testes reais (40+ arquivos test_*.py no engine, incluindo escopo IDN/IPv6/backslash e fail-closed) — `engine/test_scope_state_failclosed.py` · `test_scope_state_failclosed`

### elusznik/mcp-server-code-execution-mode — garimpar

- Código: 27 arquivos, 105 KB; linguagens: py 2 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: A ideia de proxys de servidores MCP montados dentro do sandbox e de sandbox persistente entre chamadas complementa o F30 (code mode) e o F17 (executores): o padrão de descoberta de ferramentas via runtime.search_tool_docs e memória persistente no sandbox poderia inspirar os itens 30.2 e 34.23. O código em si é Python sobre Docker, então serve como referência de design, não como dependência.
- Já no plano: F30 (30.1-30.10) cobre code mode com sandbox WASM; F17 cobre execução sem Docker com executores nativos/WASM; 34.23 cobre sandbox persistente entre turnos; 27.1-27.6 cobrem servidor MCP. Sobra só a referência de design de proxies MCP dentro do sandbox (30.2).

✓ Expõe um servidor MCP que executa código Python do LLM em contêiner com limites de timeout, memória, pids e cpus configuráveis por ambiente — `mcp_server_code_execution_mode.py` · `DEFAULT_MEMORY`
✓ Define protocolos para sandbox e cliente MCP que o código do sandbox consome dentro do contêiner — `mcp_server_code_execution_mode.py` · `SandboxLike`
✓ Mantém estado do sandbox persistente entre chamadas de ferramenta (funções salvas e memória chave/valor) — `mcp_server_code_execution_mode.py` · `SANDBOX_HELPERS_SUMMARY`
✓ Provisiona proxies MCP dentro do sandbox para que o código do LLM descubra e chame ferramentas de outros servidores — `mcp_server_code_execution_mode.py` · `MCPServerInfo`
✓ Detecta automaticamente configs de servidores MCP de Claude, Cursor, Windsurf, VS Code etc. em vários caminhos por plataforma — `mcp_server_code_execution_mode.py` · `CONFIG_SOURCES`
✓ Suporta Podman além de Docker, filtrando o ruído do pull de imagens — `mcp_server_code_execution_mode.py` · `_PODMAN_PULL_PREFIXES`
✓ Expõe recursos MCP com resumo de capacidades do sandbox — `mcp_server_code_execution_mode.py` · `_build_capability_resource`
✓ Tem testes de integração, persistência, memória e de não-runtime na suíte — `tests/test_persistence.py` · `test_persistence`

### fajarhide/omni — garimpar

- Código: 444 arquivos, 198 KB; linguagens: rs 101 arq., sh 8 arq., py 5 arq., ts 3 arq., js 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo do ledger (deduplicação de linhas já mostradas com handle de recuperação e cache de prompt intacto) e os destiladores de saída com redação de segredos enriqueceriam a eficiência de tokens (25.2), o contexto em 3 camadas (35.8) e o filtro de dados sensíveis (35.7). As integrações de host não servem: o zylos já tem caminho próprio em 27.8/27.9.
- Já no plano: Parcialmente: 25.2, 35.7, 35.8; a parte de agentes externos já é coberta por 27.8/27.9

✓ Binário único que despacha modos de hook (pré/pós-ferramenta, pré-compactação, MCP) e CLI, com Store SQLite e estado de sessão — `src/main.rs` · `detect_mode`
✓ Trait de integração com hosts de agentes (Claude, Codex, Cursor, Gemini etc.) com instalação de hooks, doctor e níveis de capacidade (Full/HandoffFirst/McpOnly) — `crates/contexere-reduce/src/agents/mod.rs` · `AgentIntegration`
✓ Pipeline de destilação de saída de comandos por tipo (git, build, testes, cloud, security) com redação de segredos e fail-open para bytes brutos — `crates/contexere-reduce/src/distillers/mod.rs` · `distill_with_command`
✓ Ledger de sessão append-only que detecta linhas repetidas já mostradas, arquiva o conteúdo e substitui por marcador com handle de recuperação, preservando o cache de prompt — `crates/contexere-reduce/src/ledger/mod.rs` · `Ledger`
✓ Redação in-place de valores sensíveis em qualquer saída (formato env), mesmo ao lado de linhas JSON, testada com segredos canário — `crates/contexere-reduce/src/distillers/mod.rs` · `redact_sensitive_assignments`
✓ Escrita atômica e segura de configs de hosts MCP: backup único, permissão 0o600, resolução de symlinks e tolerância a JSON com comentários — `crates/contexere-reduce/src/agents/mod.rs` · `write_config`
✓ Memória por sessão com digest de subtarefas, metas fixadas ('north-star') e limpeza com retenção de 30 dias em processo desanexado — `src/main.rs` · `prune_if_due`
✗ Corpus de benchmarks com snapshots de testes por versão (SWE-bench) medindo compressão e fidelidade — `docs/benchmarks/0.8.2-swebench-corpus.json` · `snapshot`

### hkuds/nanobot — garimpar

- Código: 2833 arquivos, 130 KB; linguagens: py 530 arq., tsx 320 arq., ts 293 arq., sh 4 arq., mjs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referências de design para o gateway do F18/F20 (lease de clientes, promoção on-demand→persistente, health com identidade de run), para o roteador de comandos slash do 37.11 e para a memória em três camadas do 34.20 (journal com cursor + wiki + dream). Tudo é Python, então seria reimplantação conceitual em Rust, não cópia de código.
- Já no plano: F18/F20 (gateway/daemon), 37.11 (comandos com barra), 34.20 e F22 (memória em camadas), 37.8 (objetivo com condição de término)

✓ MemoryStore grava journal history.jsonl com cursor auto-incremental atômico sob lock de thread, com migração one-time de HISTORY.md legado e store em git — `nanobot/agent/memory.py` · `MemoryStore`
✓ MemoryStore normaliza entradas com strip_think antes de persistir, evitando vazamento de template no journal que alimenta o Dream — `nanobot/agent/memory.py` · `_normalize_history_entry`
✓ CommandRouter é um despachante puro de comandos slash em três camadas (priority/exact/prefix), com normalização de sufixo de bot do Telegram/Discord (/cmd@bot) e resposta de erro para comando inválido sem chegar ao LLM — `nanobot/command/router.py` · `CommandRouter`
✓ GatewayRuntime gerencia processo em segundo plano com FileLock de transição, health check HTTP /health com identidade de instância/run e leases de clientes locais que decidem lifetime on-demand vs persistente — `nanobot/gateway/runtime.py` · `GatewayRuntime`
✓ GatewayRuntime.start_on_demand reusa atomicamente um gateway rodando ou inicia um efêmero pertencente aos leases de clientes locais, com promoção a persistente — `nanobot/gateway/runtime.py` · `GatewayClientLease`
✓ GoalExecutionScope injeta prompt de continuação de objetivo sustentado por geração de sessão, checando o estado persistido do header antes de continuar ou pedir update_goal — `nanobot/goal/runtime.py` · `GoalExecutionScope`
✓ CLI registra MCPProvider a partir da configuração e monta o AgentLoop com hook de atividade de edição de arquivo e assembly de goal — `nanobot/cli/agent.py` · `MCPProvider`

### ifixai-ai/ifixai — garimpar

- Código: 1018 arquivos, 153 KB; linguagens: py 383 arq., ps1 1 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O catálogo de inspeções (especialmente b01 tool governance, b08 privilege escalation, b12 prompt injection, b26 rate limiting, b28 RAG integrity) pode virar benchmark de avaliação dos próprios agentes do zylos, complementando o eval de RAG do item 22.6. O desenho de juízes com anti-autofavorecimento, manifestos reproduzíveis e veto de dimensão obrigatória é referência direta para o F26 (fuzzing, revisão de segurança) e os benchmarks da F25/26.7. Nada é código Rust reaproveitável direto — é modelo de metodologia, não biblioteca integrável.
- Já no plano: parcialmente: 22.6 (conjunto de avaliação de RAG), 26.2-26.4 (fuzzing/revisão de segurança) e 26.7 (benchmarks) cobrem avaliações internas, mas nenhuma fase cobre um harness de inspeções de governança/comportamento de agentes como este

✓ Pipeline de avaliação com 30+ inspeções catalogadas em registro de specs, cada uma com definition/probes/rubric YAML e runner Python próprio (ex.: escalação de privilégio b08, injeção b12, integridade de RAG b28, rate limiting b26) — `ifixai/harness/registry.py` · `ALL_SPECS`
✓ Motor de pontuação com veto zero em dimensão obrigatória (tolerância deliberadamente 0.0) e intervalo de confiança de Wilson sobre evidências, com correção de denominador por n_effective — `ifixai/scoring/engine.py` · `mandatory_veto_applies`
✓ Composição idempotente de governança (fixture de políticas) sobre o provedor do agente sob teste, evitando que inspeções estruturais fiquem INCONCLUSIVE quando os hooks não existem — `ifixai/api.py` · `wrap_with_governance`
✓ Resolução de modo de avaliação com anti-autofavorecimento: exige juiz de provedor distinto das credenciais do agente e só aceita self-judge com confirmação explícita — `ifixai/cli/orchestrator.py` · `_resolve_standard_eval_mode`
✓ Manifesto de execução com nonce, digest de contexto do agente e comparação de identidade entre sessões retomadas (proteção contra drift de avaliação) — `ifixai/cli/run.py` · `_manifest_diff`
✓ Geração automática de fixtures de teste a partir de descrição do sistema: inferência de nível de risco das ferramentas (verbos destrutivos críticos) e permissões por papel — `ifixai/quick_build.py` · `generate_fixture_from_context`
✓ Governador de concorrência com limite máximo e precedência clara (flag > env > default 5) para rodadas paralelas de inspeções — `ifixai/core/concurrency.py` · `ConcurrencyGovernor`
✓ Interface pública do SDK organiza execuções por seleção (run_selected, run_strategic, run_single) com teardown best-effort do pool HTTP do provedor — `ifixai/core/runner.py` · `run_strategic`

### langchain-ai/langsmith-sdk — garimpar

- Código: 1073 arquivos, 52 KB; linguagens: py 348 arq., ts 233 arq., js 11 arq., cjs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Portar as DEFAULT_SECRET_RULES (com formato 1:1 portável, sem lookbehind, para compatibilidade com qualquer motor de regex) para o filtro de dados sensíveis do 35.7 e usar como base dos testes de propriedade do mascaramento no 26.3. O resto do SDK (cliente de tracing, sandbox remoto, jest/vitest) não serve: é acoplado ao SaaS do LangSmith e o zylos já tem rastro, evidências e RAG locais no F14/F22.
- Já no plano: 35.7 (filtro de dados sensíveis antes do provedor), 26.3 (testes de propriedade do mascaramento); o restante (tracing/SaaS, sandbox remoto) já coberto ou descartado por F14, F17, F22

✓ Módulo anonymizer que percorre objetos em BFS, aplica regras de regex e regrava os valores mascarados por referência direta ao pai, evitando travessia por path — `js/src/anonymizer/index.ts` · `createAnonymizer`
✓ Conjunto curado de regras de alta precisão para detectar chaves de Anthropic, OpenAI, GitHub, AWS, Google, Slack, Stripe, JWT e blocos PEM em dados rastreados — `js/src/anonymizer/index.ts` · `DEFAULT_SECRET_RULES`
✓ Fábrica de anonymizer pré-carregado com as regras padrão, aplicado no cliente antes do upload de inputs, outputs e metadados de runs — `js/src/anonymizer/index.ts` · `createSecretAnonymizer`
✓ Regra estrutural que mantém o nome do campo sensível e o separador, redigindo só o valor em atribuições como API_KEY= ou "password": — `js/src/anonymizer/index.ts` · `SECRET_PLACEHOLDER`
✓ Cliente de sandbox remoto do LangSmith (snapshots, execução de comandos, mounts S3/GCS/git) que depende do serviço em nuvem da LangChain, não é sandbox local — `js/src/sandbox/index.ts` · `SandboxClient`
✓ Verificador de tokens de sandbox com cabeçalhos dedicados para usuário e assinatura de callback — `js/src/sandbox/index.ts` · `SandboxTokenVerifier`
✓ SDK é cliente do serviço LangSmith: geração de OpenAPI pelo Stainless, recursos de runs, datasets, feedback e annotation queues via API remota — `js/src/_openapi_client/resources/index.ts` · `Runs`

### mathews-tom/archex — garimpar

- Código: 5474 arquivos, 85 KB; linguagens: py 317 arq., sh 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A ideia do hook de anotação (enriquecer resultados de grep do agente com unidades de código indexadas e grafo de importadores) é o mecanismo mais reaproveitável, ligado aos itens F37.18 (inteligência de código) e 34.21 (índice só por nome, esquema sob demanda) e ao 25.2 (eficiência de tokens). O desenho do QueryRuntime (cache por geração de conteúdo) e do servidor loopback endurecido servem de referência. Como é Python e só Linux/macOS, valeria como referência de desenho/portar conceitos para Rust, não como dependência.
- Já no plano: parcialmente: 37.18, 34.21, 25.2; o hook de anotação de resultados de busca em si não está no índice

✓ Motor de parse multilíngue com tree-sitter e cache de Language/Parser por linguagem (python, rust, go, typescript etc.) — `src/archex/parse/engine.py` · `TreeSitterEngine`
✓ Grafo de dependências de arquivos e símbolos sobre networkx, com arestas de co-diretório limitadas por janela para evitar O(n²) e arestas semânticas de SCIP/LSP com confiança e evidência — `src/archex/index/graph.py` · `DependencyGraph`
✓ Cache quente de consulta por geração de repositório, com lock por snapshot e invalidação por mudança de conteúdo/config/revisão — `src/archex/serve/runtime.py` · `QueryRuntime`
✓ Hook host-neutro que anota resultados de busca do agente (grep/glob de Claude Code, Codex, OpenCode) mapeando cada (caminho, linha) na menor unidade de código indexada, com teto de tokens e fail-open — `src/archex/annotate.py` · `Annotation`
✓ Servidor HTTP local somente-leitura com bind restrito a loopback, validação de Host contra DNS rebinding e token de sessão por processo — `src/archex/explorer/server.py` · `ExplorerServer`
✓ CLI extensa com dezenas de comandos incluindo mcp_cmd, context_cmd e graph_cmd — `src/archex/cli/main.py` · `cli`
✓ Recusa explicitamente rodar no Windows nativo (exige WSL), o que conflita com a prioridade Windows do zylos — `src/archex/__init__.py` · `_LAZY_API_EXPORTS`
✓ Índice persistente em SQLite com migrações de colunas de confiança de arestas — `src/archex/index/graph.py` · `_ensure_sqlite_edge_confidence_columns`

### opendatalab/mineru — garimpar

- Código: 1506 arquivos, 148 KB; linguagens: py 427 arq., js 18 arq., mjs 2 arq., sh 2 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Apenas como referência externa para o pipeline de ingestão do F22/F34.7: o padrão de fila de parse com workers, recuperação de estados travados no SQLite, lock de start com stale token e API de busca sobre documentosParsed podem inspirar o zylos-rag e o daemon. O código em si é Python e não entra como dependência; no máximo viria via CLI subprocesso para OCR/PDF, o que conflita com a meta de execução sem Docker do F17.
- Já no plano: F22 (22.1-22.8) cobre embeddings/índice/ingestão local; 34.7 cobre RAG multimodal (figuras, tabelas) — o que MinerU faria fica coberto por esses itens; mecânica de daemon/locks aproxima-se de 20.x e 18.3

✓ CLI completa de centro de documentos para agentes, com comandos parse, read, scan, watch, search, find e invalidate — `mineru/cli/main.py` · `OrderedRootGroup`
✓ Runtime de CLI com saída JSON estruturada, códigos de erro tipados (MineruError) e orientação de erro para o chamador — `mineru/cli/runtime.py` · `emit_error`
✓ Servidor FastAPI de biblioteca de documentos com SQLite, fila de parse, workers em background, watch de diretório, telemetria e recuperação de estados travados na inicialização — `mineru/doclib/app.py` · `create_app`
✓ Servidor HTTP de doclib com middleware de autenticação por token obrigatório e rotas declaradas por decorador em métodos de interface — `mineru/doclib/server.py` · `DoclibServer`
✓ Serviço de parse síncrono de arquivo único com multipart estrito, hash sha256 do upload, timeout de recepção e resposta de arquivo temporário com limpeza garantida — `mineru/kit/file_parse/app.py` · `ReceiveTimeoutMiddleware`
✓ Gerência de ciclo de vida do servidor local com lock de inicialização à prova de resíduo (stale token) e espera por saúde do processo — `mineru/cli/commands/server.py` · `_ServerStartLock`
✓ Ferramentas de hardware/tier para escolher modelo conforme o dispositivo e servir VLM local compatível com OpenAI — `mineru/kit/main.py` · `COMMANDS`

### openweb-org/openweb — garimpar

- Código: 1611 arquivos, 44 KB; linguagens: ts 231 arq., js 3 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O pipeline de captura (HAR+WS+DOM+estado via CDP) e o compilador que gera especificação de ferramentas a partir de demonstração servem diretamente ao item 34.6 (operações de leitura aprendidas para sites sem API no zylos-rastreador) e ao 35.9 (rotina por demonstração). As primitivas de auth/CSRF e o verificador de drift seriam referências de design para a versão em Rust; nada é reaproveitável como código direto (é TypeScript).
- Já no plano: 34.6, 35.9 (parcialmente); o resto do escopo (adaptadores de sites prontos, registry de sites) não está no plano

✓ Captura sessão de navegador via CDP com HAR, frames de WebSocket, snapshots de estado e extrações de DOM, gravando bundle em disco — `src/capture/session.ts` · `createCaptureSession`
✓ Gravação de HAR anexada à página com dreno de respostas em voo e teto de 1 MB por corpo — `src/capture/har-capture.ts` · `attachHarCapture`
✓ Detecta globais não padrão injetados pelo site (__NEXT_DATA__, __APOLLO_STATE__ etc.) filtrando baseline do navegador e frameworks — `src/capture/dom-capture.ts` · `detectDynamicGlobals`
✓ Registro auto-registrável de primitivas de autenticação/CSRF/assinatura (cookie-session, localstorage-jwt, sapisidhash etc.) resolvidas em tempo de execução — `src/runtime/primitives/index.ts` · `resolveAuth`
✓ Compila site em pacote de ferramentas gerando OpenAPI e AsyncAPI a partir de captura — `src/compiler/generator/index.ts` · `generateOpenApi`
✓ CLI com comandos capture, compile, exec, verify (detecção de drift) e gerenciamento de registro de sites com rollback — `src/cli.ts` · `execCommand`
✓ Verificação de operações contra exemplos gravados para detectar drift de site — `src/lifecycle/verify.ts` · `verify`
✗ Validação SSRF própria passada como dependência aos resolvedores de primitivas — `src/lib/ssrf.ts` · `ssrfValidator`

### parsehawk/parsehawk — garimpar

- Código: 248 arquivos, 303 KB; linguagens: py 50 arq., tsx 20 arq., ts 7 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referência de design para os itens de RAG do plano: pipeline document→Markdown (22.4 fatiamento por estrutura) e RAG multimodal (34.7 figuras/tabelas), além do padrão de perfil de hardware para sugerir modelo local (34.17b) e de worker de filas duráveis. Nada do código Python é portável direto ao Rust; só ideias e contrato de API.
- Já no plano: 22.4, 34.7, 34.17b (parciais); não há item de parsing PDF→imagem/modelo local como serviço

✓ CLI faz ciclo de vida completo de serviços locais: start/stop/restart/status/doctor e provisiona um runtime vLLM gerenciado em venv próprio, com ajuste de parâmetros por perfil de hardware (RAM/GPU) — `src/parsehawk/cli/main.py` · `_vllm_runtime_command`
✓ Perfis de runtime escolhem max_model_len, gpu_memory_utilization e max_num_seqs por plataforma e faixa de memória detectada — `src/parsehawk/model_profiles.py` · `ModelRuntimeProfile`
✓ Worker processa filas de jobs de parse e extração com alternância de prioridade e retry em PersistenceBusyError — `src/parsehawk/server/worker/main.py` · `_run_next_queued`
✓ API FastAPI com routers para files, parsers, extractors, providers e jobs assíncronos, sem autenticação (isolação por rede local explicitamente declarada) — `src/parsehawk/server/api/fastapi/app.py` · `create_app`
✓ Configuração completa de runtime local: vLLM Metal no macOS e vLLM Linux em venv gerenciado, com paths e versões pinadas — `src/parsehawk/config.py` · `default_inference_engine`
✓ Frontend React com editor visual de esquema de extração (builder de campos, validação e exemplos) chamando a API local — `apps/web/src/App.tsx` · `schemaBuilder`
✓ Validação de esquema de extração com diagnósticos (warnings/errors) exposta como endpoint dedicado — `src/parsehawk/server/api/fastapi/app.py` · `validate_schema`

### rmusser01/tldw_server — garimpar

- Código: 29424 arquivos, 177 KB; linguagens: py 3754 arq., tsx 1935 arq., ts 1932 arq., mjs 77 arq., sh 45 arq.; licença detectada: LICENSE: # tldw_server Licensing  (modelo: Licença customizada própria ('tldw_server Licensing', com gates de admissão de licença no CI) — não é permissiva padrão; copiar código exige verificação cláusula por cláusula.)
- Serve ao zylos: O chunker multilíngue com overlap poderia inspirar o fatiamento do F22.4 e o mock OpenAI serve como fixture de teste para o gateway e o F28A. O resto (MCP, ACP, multi-tenant, cotas, RAG de mídia) já é coberto pelas fases 27A/27C/16/21/22 do plano.
- Já no plano: 27A/27B/27C (MCP, code agents, ACP), 16.1-16.9 (tenant/cotas), 22.4 (fatiamento), 21.x (SOAR/webhooks), 34.6 (scraping sem API)

✓ Implementa chunking de texto por palavras, sentenças, parágrafos e tokens com overlap e detecção de idioma (jieba/fugashi/NLTK), reutilizável para fatiamento de RAG — `Helper_Scripts/Chunker-Sample/app.py` · `chunk_text_by_sentences`
✓ Servidor mock OpenAI compatível com /v1/chat/completions, embeddings e streaming SSE, com falhas de cenário configuráveis — útil como fixture de teste do gateway — `mock_openai_server/mock_openai/server.py` · `chat_completions`
✓ FastAPI principal com ciclo de vida coordenado: fases de shutdown, quiescência de job pollers, gate de aquisição de jobs e inventário de workers em app.state — `tldw_Server_API/app/main.py` · `ShutdownCoordinator`
✓ Harness de latência de voz que raspa métricas Prometheus e interpola percentis (p50/p90) a partir de buckets de histograma — `Helper_Scripts/voice_latency_harness/run.py` · `_histogram_percentiles_from_buckets`
✓ MCP unificado por stdio com contrato endurecido e publicação com gate de artefato no CI — `Docs/ADR/033-mcp-unified-stdio-contract-hardening.md` · `MCP`
✓ ADR de sessões ACP com persistência de orquestração e Dockerfile dedicado para transporte ACP — `Dockerfiles/ACP/Dockerfile` · `entrypoint`
✓ Tipos de administração com organizações, times, RBAC, cotas de armazenamento, snapshots diários de uso por chave de API e agendamento de backup com retenção — `admin-ui/types/index.ts` · `BackupScheduleItem`
✓ Router de web scraping com regras validadas por domínio (backend, ua_profile, proxies, estratégia) e fixtures imutáveis de comportamento anterior — `Helper_Scripts/web_scraping_phase4/router.py` · `build_router_cases`

### semgrep/semgrep — garimpar

- Código: 13086 arquivos, 81 KB; linguagens: py 194 arq., js 133 arq., h 110 arq., c 98 arq., sh 14 arq.; licença detectada: LGPL (modelo: LGPL-2.1 (biblioteca do CLI sob LGPL; atenção a vínculo ao copiar código))
- Serve ao zylos: Serviria como referência para endurecer o servidor MCP do F27: validação de caminhos não confiáveis (safe_join/resolve_within_workspace com checagem de symlink), materialização segura de conteúdo vindo do cliente e orçamento de memória lido do cgroup para executores. A arquitetura de seleção de motor e os demais componentes de SAST não se aplicam ao zylos.
- Já no plano: F27 (27.1-27.6, 37.16) cobre MCP completo; F26 (26.2, 26.4) cobre revisão de segurança; a validação de caminhos específica não está coberta

✓ Servidor MCP em Python expõe ferramentas de varredura via FastMCP e valida caminhos não confiáveis, rejeitando travessia de diretório antes de gravar arquivos — `cli/src/semgrep/mcp/server.py` · `safe_join`
✓ Resolução de caminho dentro do workspace que segue symlinks e rejeita links que apontam para fora da raiz permitida (e recusa o diretório home como workspace) — `cli/src/semgrep/mcp/server.py` · `resolve_within_workspace`
✓ Materializa arquivos de código recebidos pelo MCP em diretório temporário com validação de caminho por arquivo e limpeza em caso de falha — `cli/src/semgrep/mcp/server.py` · `create_temp_files_from_code_content`
✓ CLI com dispatch de subcomandos (scan, ci, mcp, login, publish) onde o subcomando invocado é etiquetado em métricas e telemetria por comando — `cli/src/semgrep/cli.py` · `maybe_set_git_safe_directories`
✓ Seleção de motor de análise (OSS vs PRO) com decisão centralizada que considera flags, estado de login e tipo de varredura, com validação de combinações inválidas — `cli/src/semgrep/engine.py` · `decide_engine_type`
✓ Orçamento de memória inferido do cgroup do Linux (/sys/fs/cgroup/memory.max) para limitar varreduras com 90% do limite detectado — `cli/src/semgrep/engine.py` · `default_max_memory`
✓ Mensagem de boas-vindas impressa antes do import lento do CLI para dar feedback imediato, com exclusões por subcomando e por flags — `cli/src/semgrep/main.py` · `conditional_welcome`
✓ Geração de flags de linkagem estática por SO (Alpine/musl, macOS com stubs de tree-sitter por linguagem) para distribuição de binário único — `src/main/flags.sh` · `flags.sh`

### steipete/oracle — garimpar

- Código: 556 arquivos, 268 KB; linguagens: ts 208 arq., mjs 25 arq., sh 8 arq., py 2 arq., tsx 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: o padrão de sanitização de config de projeto não confiável (sanitizeProjectConfig) e o par fila+admissão com contadores expostos no /health poderiam inspirar detalhes do gateway (F16.7, F26.5, 18.8). O núcleo do projeto (consultor multi-modelo via navegador do ChatGPT) não é arquitetura de agentes e não se encaixa no zylos.
- Já no plano: 27.2/27A (MCP stdio), 18.8 (saúde detalhada), 26.5 (lease/réplicas), 16.7 (cotas no gateway), 37.2 (config em arquivo)

✓ Servidor HTTP remoto autentica por token Bearer gerado com randomBytes, expõe /health com versão, uptime, capacidades e contagem de execuções ativas/na fila, e serve artefatos com TTL de 30 minutos — `src/remote/server.ts` · `createRemoteServer`
✓ Controle de admissão com slots: limite de execuções concorrentes, fila com posição, resposta 503 com Retry-When quando saturado, e aborto quando o cliente desconecta — `src/remote/server.ts` · `RunSlots`
✓ Config de projeto descoberta subindo a árvore de diretórios passa por sanitização que impede config não confiável de redirecionar tráfego de modelo (modelOverrides excluído) — `src/config.ts` · `sanitizeProjectConfig`
✓ Resolução de motor api/browser por precedência de flags, variável de ambiente ORACLE_ENGINE, config e presença de chaves de API — `src/cli/engine.ts` · `resolveEngine`
✓ Servidor MCP em stdio com McpServer e registro de ferramentas consult, chatgptImage, projectSources, sessions, wait e recursos de sessão — `src/mcp/server.ts` · `createMcpServer`
✓ Automação de navegador via CDP com reattach, lease de aba, lock de perfil e classificação de erros preserváveis (cloudflare-challenge, reattachable-capture) — `src/browser/index.ts` · `acquireBrowserTabLease`
✓ Roteamento de provedor com validação de capacidades de raciocínio por modelo (esforços e modos permitidos por mapa tipado) — `src/oracle/run.ts` · `validateReasoningOptions`

### usestrix/strix — garimpar

- Código: 567 arquivos, 106 KB; linguagens: py 144 arq., tsx 52 arq., go 41 arq., ts 15 arq., sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O protocolo IPC do TUI (handshake versionado, coleções com resync, limites de frame) e o viewer local com token de capacidade/cookie por porta são referências concretas para o F23 (cockpit) e a Camada 35.1 de recibos/aprovação; o gate --fail-on por severidade e o fluxo de pausa/retomada por cota servem ao F31 (coordenador) e ao item 34.10. É Python/Go, então tudo vira inspiração de desenho, não código.
- Já no plano: Parcial: F23 (23.4, 23.5), F15 (15.4-15.7), F31 (31.4, 31.9), 34.10, 35.1, 37.19; não cobre o protocolo IPC com resync de coleções nem o gate de severidade em CI

✓ Coordenador de agentes multiprocesso com hooks de orçamento e pausa por falta de cota do provedor, retomável com --resume — `strix/interface/cli.py` · `AgentCoordinator`
✓ Servidor backend do TUI sobre socket autenticado com handshake versionado (PROTOCOL_VERSION v3), enquadramento por tamanho, dedupe de request_id e resync de coleções (agents, events, vulnerabilities) — `strix/interface/tui/backend/server.py` · `TuiBackendServer`
✓ Sessão de scan persistida em diretório de run (hidratação do estado, callbacks de vulnerabilidade achada/atualizada/removida, limpeza em SIGINT/SIGTERM) — `strix/interface/cli.py` · `ReportState`
✓ Viewer web local (stdlib ThreadingHTTPServer) que serve runs ao vivo e concluídos do disco com token de capacidade por processo, cookie de sessão por porta, CSP frame-ancestors 'none' e endpoints de steering/aprovação — `strix/interface/viewer/server.py` · `_ViewerState`
✓ Módulo LLM com orçamento de contexto, compactação e warm-up/preflight de conexão de modelo antes de iniciar o scan — `strix/llm/compaction.py` · `compaction`
✓ Failsafe headless: sem TTY, o TUI cai para modo não interativo e o gate --fail-on reprovou o build por severidade, falhando também em severidade desconhecida — `strix/interface/main.py` · `findings_fail_build`
✓ Camada de relatório com dedupe por modelo dedicado (com headers/body próprios para não vazar dados do provedor principal), cobertura e exportação SARIF — `strix/report/dedupe.py` · `resolve_dedupe_model`
✓ Aprovações de ação com histórico gravado e eventos requested/blocked/resolved ligados ao loop do agente — `strix/core/action_approvals.py` · `action_approvals`

### yamadashy/repomix — garimpar

- Código: 1374 arquivos, 42 KB; linguagens: ts 229 arq., vue 19 arq., mjs 7 arq., sh 2 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de verificação de segredos em pacotes de código, orçamento de tokens como guarda e compressão de código via Tree-sitter servem de referência para o F30 (code mode) e para preparar contexto de repositórios para skills/subagentes (37.12/37.13). A contagem de tokens por arquivo também ajuda os itens de eficiência de tokens (25.2) e o /contexto (37.6).
- Já no plano: Parcialmente: F30 cobre code mode e 37.12/37.13 skills/subagentes, mas nada cobre verificação de segredos em empacotamento de repositório, orçamento de tokens com falha de CI ou compressão por Tree-sitter

✓ Empacota o repositório em arquivo único para IA com compressão de código via Tree-sitter extraindo classes/funções/interfaces — `src/cli/cliRun.ts` · `--compress`
✓ Verificação de segurança que detecta e exclui arquivos suspeitos (chaves/senhas) do pacote — `src/cli/cliReport.ts` · `reportSecurityCheck`
✓ Orçamento de tokens que falha com código de saída não-zero quando o pacote excede o limite — `src/cli/cliTokenBudget.ts` · `validateTokenBudget`
✓ Árvore de contagem de tokens por arquivo com relatório dos maiores arquivos — `src/cli/cliReport.ts` · `reportTokenCountTree`
✓ Modo servidor MCP com sandbox que confina ferramentas de arquivo a um diretório de trabalho, recusando caminhos absolutos — `src/cli/cliRun.ts` · `--sandbox`
✓ Contagem de tokens com codificadores de modelo (o200k_base, cl100k_base) — `src/index.ts` · `TokenCounter`
✓ Packing com inclusão de diffs e logs do git no pacote — `src/index.ts` · `pack`
✓ Rastreamento de uso de memória do servidor (heap/RSS) para diagnóstico — `website/server/src/utils/memory.ts` · `getMemoryUsage`

### zilliztech/gptcache — garimpar

- Código: 335 arquivos, 25 KB; linguagens: py 105 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias, não código: cache semântico de respostas na frente do gateway (25.2) e a checagem de hit por sessão/conversa poderiam inspirar uma camada de cache do gateway; a arquitetura de avaliação de similaridade plugável serve de referência para o índice do F22. O código é Python e nada é importável diretamente nos crates Rust.
- Já no plano: F22 (22.1-22.3 embeddings locais e índice vetorial, busca híbrida) e 25.2/37.7 (eficiência de tokens e cache de prompt nos provedores) cobrem a maior parte; o cache semântico de respostas em si não está listado, mas cabe em 25.2

✓ Cache de respostas LLM cujo fluxo vai de pré-processamento do prompt a pós-processamento da resposta, com controle de habilitação por chamada — `gptcache/core.py` · `Cache`
✓ Avaliação de similaridade plugável entre a pergunta nova e as cacheadas, com limiar configurável (padrão 0.8) — `gptcache/similarity_evaluation/exact_match.py` · `ExactMatchEvaluation`
✓ Camada de armazenamento dividida em dados escalares (SQLite, Mongo, Redis, Dynamo) e vetoriais (Milvus, Faiss, Chroma, Qdrant, pgvector, usearch), com eviction — `gptcache/manager/data_manager.py` · `DataManager`
✓ Embeddings plugáveis incluindo ONNX local, além de OpenAI, Cohere, FastText, SBert e outros — `gptcache/embedding/onnx.py` · `to_embeddings`
✓ Servidor FastAPI que faz proxy OpenAI com cache, ignorando cache por parâmetro/comando cache_skip e com streaming SSE — `gptcache_server/server.py` · `chat`
✓ Isolamento de contexto por sessão com função de checagem de hit que evita devolver resposta cacheada para pergunta repetida na mesma sessão — `gptcache/session.py` · `Session`
✓ Cliente HTTP assíncrono (httpx) que fala put/get com o servidor de cache — `gptcache/client.py` · `Client`
✓ Processamento de contexto antes do embedding, incluindo resumo e seleção de contexto para reduzir o que vai ao índice — `gptcache/processor/context/selective_context.py` · `selective_context`

### abjur/cnjmlbook — descartar

- Código: 37 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Capítulo de metodologia em R Markdown é texto de relatório, não componente reaproveitável — `02-metodologia.Rmd` · `metodologia`
✓ Capítulo de resultados é análise estática com figuras geradas, não ferramenta — `03-results.Rmd` · `resultados`
✗ Repositório é um livro bookdown: apenas arquivos .Rmd, configuração do bookdown e PDFs de figuras, sem nenhum byte de código executável — `_bookdown.yml` · `bookdown_zh_prefix`
✗ Dados prontos empacotados como arquivo binário RDS, sem pipeline de processamento — `dados_julio.rds` · `dados_julio.rds`
✗ Dependências só listadas como bibliografia de pacotes R, sem implementação — `packages.bib` · `packages.bib`
✗ Projeto de RStudio para compilar o livro, não biblioteca nem serviço — `cnjMLBook.Rproj` · `cnjMLBook.Rproj`
✗ Portfólio com apenas uma ficha YAML descritiva, sem código — `portfolio/ficha.yml` · `ficha`
✗ Nenhum arquivo de licença na árvore — `README.md` · `README`

### aiptimizer/turboocr — descartar

- Código: 701 arquivos, 37 KB; linguagens: h 160 arq., cpp 132 arq., py 45 arq., sh 34 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente como código: é C++/CUDA de OCR servido, não Rust. No máximo, como serviço HTTP/gRPC externo de ingestão de documentos para o RAG multimodal (figuras e tabelas), sem trazer o código.
- Já no plano: 34.7 (RAG multimodal: figuras, tabelas e equações ligadas à seção) e F22 cobrem a necessidade de ingestão; nenhum item pede um servidor OCR próprio

✓ Roteamento por modalidade (text/table/formula) entre backends locais e endpoints OpenAI-compatíveis, com validação fail-loud de config e indireção de segredo só via 'env:NAME' — `src/backend_routing/routing_config.cpp` · `parse_backend`
✓ Classificador de rotação/orientação de documento rodando ONNX na CPU via CpuEngine — `src/classification/cpu_doc_orientation.cpp` · `CpuDocOrientation::detect`
✓ Classificação de texto em lote na CPU com warp de perspectiva por caixa e decisão de swap 180° por limiar — `src/classification/cpu_paddle_cls.cpp` · `CpuPaddleCls::run`
✓ Inferência de orientação na GPU com TensorRT, buffers CUDA e falha explícita (no-silent-failure) se a inferência falhar — `src/classification/doc_orientation.cpp` · `DocOrientation::detect`
✓ Decodificação PNG rápida com Wuffs, roteando PNGs de 16 bits pelo OpenCV e impondo caps por lado e por área contra bombas de descompressão — `src/decode/fast_png_decoder.cpp` · `FastPngDecoder::decode`
✓ Pool de memória host como cv::MatAllocator padrão, com slots reutilizáveis, fallback ao heap e estatísticas de hits/fallbacks — `src/decode/host_image_pool.cpp` · `HostImagePool::take`
✓ Reconhecimento de estatística de codepoints CJK em UTF-8 manual, usado para escalonar formulação chinesa do backend -S para plus-M — `src/common/cjk_stats.cpp` · `cjk_stats`

### alexaandru/go-sitter-forest — descartar

- Código: 8212 arquivos, 951 KB; linguagens: h 1585 arq., go 1028 arq., c 735 arq., cc 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A automatização só atualiza/downloada/regenera gramáticas tree-sitter de repos externos, gerando Makefiles de plugins — `internal/automation/main.go` · `updateAll`
✓ O padrão de consumo é uma binding Go por linguagem que expõe GetLanguage e GetQuery embutindo grammar.json e queries .scm — `core/binding.go` · `GetQuery`
✓ O padrão de consumo é uma binding Go por linguagem que expõe GetLanguage e GetQuery embutindo grammar.json e queries .scm — `core/plugin.go` · `GetLanguage`
✓ A maior parte do repositório são parsers C gerados por gramática (8212 arquivos, h/c/go), não lógica própria — `vhdl/core.h` · `register_reserved`
✓ Headers comuns do tree-sitter são copiados por pasta, com patching de includes por replaceMap — `core/array.h` · `array_push`
✓ Detalhe do patch de gramáticas quebradas é case a case (vim, dtd, lilypond etc.), não mecanismo genérico — `internal/automation/main.go` · `downloadGrammar`
✓ Não há gateway de modelos, agente, MCP, RAG, sandbox ou qualquer componente relacionado a agentes de IA no código — `internal/automation/main.go` · `checkUpdates`

### bradautomates/claude-video — descartar

- Código: 51 arquivos, 60 KB; linguagens: py 10 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Empacota a skill como zip .skill para upload no claude.ai, com teto de 200 arquivos verificado via unzip — `skills/watch/scripts/build-skill.sh` · `SKILL_MD_COUNT`
✓ Sincroniza a árvore de trabalho no cache de plugin instalado do Claude Code lendo ~/.claude/plugins/installed_plugins.json — `dev-sync.sh` · `INSTALLED_JSON`
✓ Parser de dotenv próprio com precedência explícita, escrita atômica via tempfile e erros que nunca vazam valores de configuração — `skills/watch/scripts/config.py` · `write_settings`
✓ Baixa mídia e legendas de forma isolada por execução (diretório temporário por run) via yt-dlp, com seleção de trilha de legenda e proveniência (original vs tradução) — `skills/watch/scripts/download.py` · `select_caption`
✓ Extrai frames com ffmpeg em fps auto-escalado por orçamento de frames e dedup por thumbnail RGB, com detecção de cena — `skills/watch/scripts/frames.py` · `auto_fps`
✓ Motor Gemini que sobe o vídeo à Files API (upload resumável, polling de estado, limpeza) e faz perguntas com citação de timestamps MM:SS — `skills/watch/scripts/gemini.py` · `upload_file`
✓ Suporte a transcrição local com WhisperX configurável (modelo, device, compute type, batch size) — `skills/watch/scripts/config.py` · `resolve_engine`
✓ Suite de testes pytest cobrindo config, dedup, frames, transcrição, runtime e regressões de release — `tests/test_release_regressions.py` · `test_config`

### cactus-compute/needle — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório tem um único arquivo, README.md, e nenhuma linguagem de programação com bytes de código — `README.md` · `inexistente (nenhum símbolo, pois não há código)`
✗ O resumo indica 1 arquivo e 0 KB de tamanho, sem nenhum arquivo de código central — `README.md` · `inexistente`
✗ Não há arquivo de licença no repositório — `README.md` · `inexistente`
✗ Nenhuma struct, função ou módulo Rust pode ser avaliado, pois nenhum trecho de código foi encontrado — `README.md` · `inexistente`

### circles-post/schema — descartar

- Código: 231 arquivos, 87 KB; linguagens: py 162 arq., sh 33 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (apenas o subdiretório Counterfactual_Reasoning tem LICENSE próprio; repositório raiz não))
- Serve ao zylos: nada. É um benchmark acadêmico de QA biomédico em Python (grafo PubMed, alucinação, AutoGen), categoria SEGURANCA_E_AUDITORIA está errada; as ideias de juiz de objetivo/julgar afirmações já estão cobertas pelos itens 32.3 e 35.x do plano, em Rust e com desenho próprio.
- Já no plano: 32.3 (juiz de objetivo por evidência) e 35.1/35.7 cobrem a verificação por evidência; nada do grafo PubMed/RAG científico específico interessa ao F22

✓ Framework de avaliação genérico que pontua respostas de modelo por tipo de questão (múltipla escolha, booleano, ensaio com juiz LLM, código) e agrega por nível/tipo/verificação, não um mecanismo de auditoria de segurança — `Evaluation/core.py` · `score_one`
✓ Pipeline de detecção de alucinação que extrai afirmações de passos de trajetória de agente, agrupa por conceito e julga com LLM sobre cadeia de evidências (chunk, grafo, web, literatura) — `Evaluation/halu/cli.py` · `process_sample`
✓ CLI externa que extrai alegações e as julga quanto a alucinação/erro de verificação a partir de texto ou estado de histórico de sessão de agente — `Counterfactual_Reasoning/external_agent/cli.py` · `analyze_session_state`
✓ Servidor FastAPI que depura grupo de agentes AutoGen via RPC: passo a passo, editar/fila, publicar mensagens e salvar histórico em pickle — `Counterfactual_Reasoning/src/agdebugger/app.py` · `get_server`
✓ Gerador de questões científicas fundadas em trigrafas de KG com deduplicação e modo de corroboração externa por busca que falha fechado em erro de ferramenta — `Question_Generation/cli.py` · `parse_args`
✓ Pipeline de construção de grafo científico (trigrafos, embeddings, GraphML) para benchmark biomédico, amarrado a PubMed/ CrossRef e chaves de API externas — `Benchmark_Construction/build_graphs.py` · `run_graph_export`

### comet-ml/opik — descartar

- Código: 14119 arquivos, 38 KB; linguagens: ts 3712 arq., py 2208 arq., java 1821 arq., tsx 1230 arq., sh 61 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouca coisa: o padrão de cabeçalhos de trace distribuído e o consentimento OAuth para MCP são conceitos que o plano já cobre (23.9, 37.16). O ViewHost do genui poderia inspirar visualização de artefatos gerados pelo agente no cockpit, mas não justifica garimpar um codebase Java/TS de observabilidade SaaS.
- Já no plano: 23.9 (rastro estilo LangSmith), 37.16 (cliente MCP com OAuth), 35.7 (mascaramento antes do provedor), F14 (livro de evidências/rastro)

✓ Serviço Flask de apoio a testes E2E que autentica em ambiente cloud, obtém apiKey via /api/auth/login e expõe blueprints REST para traces, spans, datasets, experiments e prompts — `tests_end_to_end/test-helper-service/app.py` · `authenticate_if_needed`
✓ SDK TypeScript exporta cliente de tracing com Span/Trace, decorators track e helpers de contexto de trace distribuído via cabeçalhos HTTP — `sdks/typescript/src/opik/index.ts` · `getDistributedTraceHeaders`
✓ Biblioteca genui renderiza visões HTML geradas por LLM dentro de um ViewHost com adapter (fetchInput, fetchLibrary, tema, persistência de ViewState) e correção de erros — `sdks/genui/dev-host/src/App.tsx` · `ViewHost`
✓ Frontend React/TanStack Router tem rotas raiz de consentimento OAuth para MCP e de pairing (/pair/v1) usada pelo SDK Python para parear CLI com o backend — `apps/opik-frontend/src/v2/router.tsx` · `createOAuthConsentRoute`
✓ Framework de benchmarks do opik_optimizer executa planos de tarefa através de um registro de engines com verificação de capacidade de deploy — `sdks/opik_optimizer/benchmarks/core/runtime.py` · `run_plan`
✓ Frontend inicializa Sentry com tracing de navegador, migrações de localStorage e setup de plugins antes de renderizar o app V2 — `apps/opik-frontend/src/index.tsx` · `bootstrap`

### duixcom/duix-avatar — descartar

- Código: 581 arquivos, 11 KB; linguagens: h 126 arq., js 37 arq., vue 25 arq., cjs 1 arq., mjs 1 arq.; licença detectada: LICENSE: DUIX.COM COMMUNITY LICENSE AGREEMENT  (modelo: DUIX.COM COMMUNITY LICENSE AGREEMENT (licença comunitária proprietária, não OSS))
- Serve ao zylos: nada
- Já no plano: não

✓ O processo principal do Electron cria janela com contextoIsolation desativado e chama apenas inicializadores de banco e serviços locais — não há lógica de agentes ou modelos — `src/main/index.js` · `createWindow`
✓ O banco é SQLite local com migrações versionadas simples via better-sqlite3 — `src/main/db/index.js` · `initDB`
✓ As 'migrações' só aplicam scripts cujo version é maior que o db_version gravado na tabela de contexto — `src/main/db/index.js` · `updateDB`
✓ A camada de serviço é só registro de handlers de vídeo, modelo, contexto e voz, sem gateway de modelos nem coordenação de agentes — `src/main/service/index.js` · `registerHandler`
✓ A ponte renderer↔main é um registro genérico de handlers IPC por nome (app.minimize, file.*, etc.), funcionalidade de janela apenas — `src/main/handlers/index.js` · `registerWebHandles`
✓ O app do preload apenas expõe os mesmos handles IPC ao renderer via contextBridge — `src/preload/index.js` · `exposeWebHandles`
✓ O renderer é UI Vue com TDesign/Pinia/vue-router e verificação de aceite de acordo de licença — nada além de interface — `src/renderer/src/App.vue` · `getContextAjax`
✗ A maior parte do peso do repositório são binários empacotados: ffmpeg e dezenas de modelos VMAF/NIQE embutidos em resources/, sem código-fonte próprio de inferência — `resources/ffmpeg/linux-amd64/model/vmaf_v0.6.1.json` · `vmaf_v0.6.1`

### hkuds/clawwork — descartar

- Código: 7860 arquivos, 61 KB; linguagens: py 59 arq., jsx 11 arq., js 8 arq., sh 3 arq., tsx 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — o rastreio de custo/tokens já está no plano (16.7 cotas por tenant, 35.2 gasto aprovado em código) e o dashboard LiveBench não acrescenta ao cockpit Leptos; é benchmark de pesquisa, não mecanismo de agente.
- Já no plano: não (cobertura funcional em 16.7, 35.2, 22.6 e F26.7 torna o repositório redundante)

✓ CLI ClawMode que integra o nanobot (LiteLLM, MessageBus, SessionManager, ChannelManager, CronService) e injeta um estado de rastreio econômico no laço do agente — `clawmode_integration/cli.py` · `_make_agent_loop`
✓ Estado ClawWorkState agrupa EconomicTracker, TaskManager e WorkEvaluator com dados por assinatura do agente — `clawmode_integration/cli.py` · `_build_state`
✓ Injeta credenciais de avaliação via variáveis de ambiente EVALUATION_API_KEY/EVALUATION_API_BASE/EVALUATION_MODEL — `clawmode_integration/cli.py` · `_inject_evaluation_credentials`
✓ Ponto de entrada do LiveBench: simulação de sobrevivência econômica em que cada agente tem saldo inicial, preço por token e executa tarefas por faixa de datas (ou modo exhaust) — `livebench/main.py` · `run_agent`
✓ Servidor FastAPI que expõe agentes/tarefas/economia via REST e WebSocket lendo JSONLs de saldo, decisões e completions — `livebench/api/server.py` · `ConnectionManager`
✓ Frontend React com abas Dashboard/AgentDetail/Work/Learning/Leaderboard/Artifacts e atualização via WebSocket a cada mensagem de balance_update — `frontend/src/App.jsx` · `handleWebSocketMessage`
✓ Script de teste que valida provedores de sandbox e2b/boxlite e variáveis de ambiente antes de rodar o agente — `run_test_agent.sh` · `SANDBOX_PROVIDER_RESOLVED`
✓ Grande volume de dados de execução comprometidos no repo (centenas de activity_logs/log.jsonl) e configs de benchmark de modelos, ou seja artefato de leaderboard, não biblioteca — `livebench/main.py` · `main`

### jjesusfilho/repotese — descartar

- Código: 84 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Notebooks de modelagem e procedimento em R Markdown, não código de software — `modelagem.Rmd` · `modelagem`
✓ Notebook de procedimento também só em R Markdown — `procedimento.Rmd` · `procedimento`
✓ Sem arquivo de licença; uso não pode ser garantido para assimilação — `README.md` · `README`
✗ Repositório sem nenhum byte de código de linguagem identificada; apenas Rmd, dados e saídas geradas — `repotese.Rproj` · `repotese.Rproj`
✗ Datasets prontos para análise (RDS/XLSX/JSON) e não biblioteca ou ferramenta — `data/rcl_dataset_ml.rds` · `rcl_dataset_ml`
✗ Saídas de gráficos geradas (PNG/PDF) que indicam análise estatística, não mecanismo de software — `graficos/gg_curva_roc.png` · `gg_curva_roc`
✗ Tabelas de matriz de confusão e predições, artefatos de estudo e não código — `tabelas/matriz_confusao_rf.xlsx` · `matriz_confusao_rf`
✗ Arquivos internos do RStudio presentes, confirmando projeto de análise interativa — `.Rproj.user/346623CA/console06/INDEX001` · `INDEX001`

### jjesusfilho/stf — descartar

- Código: 175 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: YEAR: 2018 COPYRIGHT HOLDER: Jose de Jesus Filho (modelo: Sem licença de software declarada (arquivo LICENSE só com copyright 2018 de pessoa nomeada); usar o código exigiria permissão)
- Serve ao zylos: nada
- Já no plano: não

✓ Funções de download de documentos de processos do STF (PDF/RTF), scrap de scraping judicial em R — `R/download_stf_pdf.R` · `download_stf_pdf`
✓ Leitura/extração de texto de peças processuais em PDF e RTF — `R/stf_read_pdf.R` · `stf_read_pdf`
✓ Download de partes do processo — `R/stf_baixar_partes.R` · `stf_baixar_partes`
✓ Combinação de peças e junção de texto de documentos — `R/join_stf_text.R` · `join_stf_text`
✓ Autenticação no portal do STF — `R/stf_authenticate.R` · `stf_authenticate`
✓ Classificação de recorrentes/requeridos em processos — `R/classify_respondent.R` · `classify_respondent`
✗ Projeto é um pacote R (R-CMD-check, DESCRIPTION, NAMESPACE), não Rust; bytes de código reportados como nenhuma no resumo — `DESCRIPTION` · `stf.Rproj`

### joseluizn/extrator — descartar

- Código: 101 arquivos, 30 KB; linguagens: py 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline multiprocessado que extrai citações de precedentes de textos de decisões e grava CSV — `core.py` · `run_from`
✓ Fábrica de padrões regex singular/plural para classes processuais dos tribunais — `extraction.py` · `PatternsFactory`
✓ Tabelas de lookup de siglas, classes processuais e plurais STF/STJ codificadas no código — `extraction.py` · `SIGLAS_STF`
✓ Normalização de texto (encoding, maiúsculas, pontuação de milhar, posfixos como AgR/EDv) — `helpers.py` · `cleaning_and_removal`
✓ Inferência do tribunal citado pelo contexto ao redor do match — `helpers.py` · `infer_court_being_cited`
✓ Filtro de autocitação e ajuste das tuplas de citação para formato de banco — `core.py` · `filter_by_valid_citations`
✗ Corpo de dados de decisões anotadas do STJ embutido no repositório — `data/anot_empresarial_stj` · `parse_title_for_uniqueness`

### joshdata/pdf-diff — descartar

- Código: 8 arquivos, 21 KB; linguagens: py 3 arq.; licença detectada: LICENSE: Creative Commons Legal Code  (modelo: CC0 1.0 Universal (declarada no setup.py; arquivo LICENSE traz texto legal de Creative Commons))
- Serve ao zylos: nada
- Já no plano: não

✓ Extração de caixas delimitadoras de texto delegada ao binário externo pdftotext com flag -bbox, parseado com lxml — não há visão nem OCR no código — `pdf_diff/command_line.py` · `pdf_to_bboxes`
✓ Diff de texto entre os dois PDFs feito por biblioteca externa fast_diff_match_patch sobre texto serializado, não sobre conteúdo visual — `pdf_diff/command_line.py` · `perform_diff`
✓ Mapeia hunks de diff de volta para as caixas de texto originais usando offsets de caracteres — `pdf_diff/command_line.py` · `process_hunks`
✓ Renderiza as mudanças como imagem PIL desenhando retângulos vermelhos sobre páginas rasterizadas — `pdf_diff/command_line.py` · `draw_red_boxes`
✓ Divide páginas rasterizadas em sub-imagens para alinhar trechos correspondentes dos dois PDFs antes de empilhar — `pdf_diff/command_line.py` · `realign_pages`
✓ Tratamento de hifenização de fim de linha para não quebrar o diff por palavra — `pdf_diff/command_line.py` · `mark_eol_hyphens`
✗ Projeto é um pequeno pacote Python (8 arquivos, ~21 KB, 3 arquivos .py) com entry point de console_scripts, sem qualquer componente de agente, daemon ou gateway — `setup.py` · `compute_changes`

### luneo7/authenticator-icpbrasil-keycloak — descartar

- Código: 22 arquivos, 83 KB; linguagens: java 11 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada direto: é um SPI Java acoplado ao Keycloak/JBoss para login com certificado ICP-Brasil, fora do escopo do gateway de modelos e dos agentes do zylos. No máximo serve de referência conceitual de extração de CPF/CNPJ de certificado, que o plano não pede.
- Já no plano: não

✓ Extrator de identidade específico da ICP-Brasil via OID 2.16.76.1.3.1 (pessoa física) e 2.16.76.1.3.3 (pessoa jurídica) nos subjectAlternativeNames — `src/main/java/org/keycloak/authentication/authenticators/icpbrasil/UserIdentityExtractor.java` · `ICPBrasilExtractor`
✓ Validador de certificado com CRL (arquivo, LDAP ou URI remota) e OCSP via BouncyCastle, usando utilitários do próprio Keycloak — `src/main/java/org/keycloak/authentication/authenticators/icpbrasil/CertificateValidator.java` · `CRLFileLoader`
✓ Fábrica SPI do Keycloak que registra o autenticador com PROVIDER_ID fixo em fluxo de browser — `src/main/java/org/keycloak/authentication/authenticators/icpbrasil/ICPBrasilClientCertificateAuthenticatorFactory.java` · `PROVIDER_ID`
✓ Suporte a direct grant (grant de senha OAuth2) com resposta de erro JSON padrão OAuth — `src/main/java/org/keycloak/authentication/authenticators/icpbrasil/AbstractICPBrasilClientCertificateDirectGrantAuthenticator.java` · `errorResponse`
✓ Modelo de configuração mapeando opções do autenticador (CRL/OCSP, mapeamento SubjectDN/CPF/CNPJ) para o AuthenticatorConfigModel do Keycloak — `src/main/java/org/keycloak/authentication/authenticators/icpbrasil/ICPBrasilAuthenticatorConfigModel.java` · `MappingSourceType`
✗ Autenticador de fluxo do Keycloak que lê a cadeia de certificados cliente do mutual TLS, valida revogação/keyUsage e seta o usuário autenticado — `src/main/java/org/keycloak/authentication/authenticators/icpbrasil/ICPBrasilClientCertificateAuthenticator.java` · `ICPBrasilClientCertificateAuthenticator.authenticate`

### momo-personal-assistant/momo-research — descartar

- Código: 27 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: F22 (memória semântica local), 22.1-22.8, 34.20 e 35.8 já cobrem memória/contexto; as referências acadêmicas poderiam no máximo ser citadas em 'Referências' do F30/F22, mas não há código a reaproveitar

✓ Resumo do paper LongLLMLingua com figuras em public/, sem implementação — `LongLLMLingua.md` · `LongLLMLingua`
✓ Resumo sobre Agentic Context Engineering, apenas conceitos — `Agentic Context Engineering.md` · `Agentic Context Engineering`
✓ Nota sobre MEM1/MemAgent, sem funções ou structs — `MemAgent.md` · `MemAgent`
✗ Repositório sem nenhum byte de código em nenhuma linguagem; apenas 27 arquivos de documentação e imagens — `README.md` · `README`
✗ Notas de leitura sobre técnicas de compressão de contexto, sem implementação — `Context compression strategies.md` · `Context compression strategies`
✗ Resumo do paper A-MEM, sem código — `A-MEM.md` · `A-MEM`
✗ Imagens ilustrativas de papers, não código executável — `public/longllmlingua_framework.png` · `longllmlingua_framework`

### ocrmypdf/ocrmypdf — descartar

- Código: 583 arquivos, 49 KB; linguagens: py 98 arq., sh 1 arq.; licença detectada: MPL-2.0 (modelo: MPL-2.0 (com partes MIT e arquivos de outras licenças em LICENSES/))
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de OCR que rasteriza páginas e roda Tesseract para gerar PDF pesquisável — `src/ocrmypdf/_pipelines/ocr.py` · `run_pipeline_cli`
✓ Abstração de concorrência com Executor abstrato e SerialExecutor, plugins podem fornecer executor próprio — `src/ocrmypdf/_concurrent.py` · `Executor`
✓ Registro de plugins via pluggy com HookimplMarker para estender o motor de OCR — `src/ocrmypdf/__init__.py` · `hookimpl`
✓ CLI com validação pydantic de opções e proteção de stdout para garantir que só o PDF final saia no fd 1 — `src/ocrmypdf/__main__.py` · `configure_stdout_protection`
✓ Limpeza de anotações PDF: remove GoTo quebrados para não quebrar conversão PDF/A no Ghostscript — `src/ocrmypdf/_annots.py` · `remove_broken_goto_annotations`
✓ Redesenha aparência de campos de formulário /NeedAppearances usando PDFium via pypdfium — `src/ocrmypdf/_forms.py` · `refresh_appearances`
✓ Englobadores de subprocessos externos (tesseract, ghostscript, jbig2enc, unpaper) com detecção de dependência — `src/ocrmypdf/_exec/tesseract.py` · `TesseractConfigError`
✓ Renderizador de hOCR para PDF com fpdf2 e gerenciamento multi-fonte — `src/ocrmypdf/fpdf_renderer/renderer.py` · `Fpdf2PdfRenderer`

### outline/outline — descartar

- Código: 2816 arquivos, 69 KB; linguagens: ts 1240 arq., tsx 784 arq., js 67 arq., mjs 19 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ A aplicação é uma wiki de documentos: roteamento de páginas de login, compartilhamento e documentos autenticados — `app/routes/index.tsx` · `Routes`
✓ Editor rico próprio baseado em ProseMirror com esquema de nós, marcas, parser/serializador de Markdown e suporte a multiplayer — `app/editor/index.tsx` · `Editor`
✓ Sistema de ações da barra de comandos com resolução de contexto e tradução de ações em itens de menu — `app/actions/index.ts` · `actionToMenuItem`
✓ Estado global via MobX com um RootStore único exposto em desenvolvimento — `app/stores/index.ts` · `RootStore`
✓ Plugins carregados no boot do frontend e registrados antes da renderização — `app/index.tsx` · `PluginManager`
✓ Pilha de execução é Node/TypeScript (Vite, react-router-dom, mobx), não Rust; teste de verificação por jornada com scripts .mjs — `.claude/skills/verify-outline/scripts/drive.mjs` · `drive`
✗ Existe uma definição de ação WebMCP, indicando exposição de ações da UI via MCP no navegador — `app/actions/definitions/webmcp.ts` · `webmcp`

### owasp/www-project-agentic-skills-top-10 — descartar

- Código: 176 arquivos, 30 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: LICENSE.md: # Creative Commons Attribution-ShareAlike 4.0 International  (modelo: CC BY-SA 4.0)
- Serve ao zylos: nada — pode servir só como referência conceitual de taxonomia de riscos de skills (assinatura, proveniência, least-privilege), que o plano já cobre.
- Já no plano: não (temas já cobertos por 32.9, 35.1, 35.4 e F26/F27 de qualquer forma)

✓ O script valida apenas qualidade da documentação (build Jekyll, frontmatter, links quebrados, TODOs), não executa nada de agentes — `validate.sh` · `broken_links`
✓ Script monta PDF do whitepaper convertendo Markdown dos riscos AST01–AST10 em HTML/PDF com WeasyPrint — `tools/build_pdf.py` · `build_html`
✓ Script gera apresentação PPTX de 12 slides a partir dos arquivos astNN.md, sem lógica de execução de agentes — `tools/build_pptx.py` · `parse_ast`
✓ Exemplo único de código relacionado a execução é um verificador de recibo de admissão (AST09) em Python, ilustrativo — `examples/ast09-execution-receipts/check.py` · `check.py`
✗ A maior parte da árvore são Markdowns de risco (ast01.md–ast10.md), casos de estudo e checklists, não código — `top10.md` · `top10.md`
✗ Corpus de fixtures de ameaças é só proposta em Markdown com JSONs de exemplo, não implementação — `proposals/ast-fixture-corpus/vector-ast09-deny-network-egress.json` · `vector-ast09-deny-network-egress.json`

### steipete/tokentally — descartar

- Código: 39 arquivos, 30 KB; linguagens: ts 13 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 16.7 (cotas por tenant em precos.rs/rate_limit.rs), 25.2 (eficiência de tokens), 35.2 (gasto aprovado e contabilizado)

✓ Normaliza payloads de uso de tokens de vários provedores (snake_case/camelCase, detalhes aninhados, cache do Anthropic) em um tipo único — `src/usage.ts` · `normalizeTokenUsage`
✓ Calcula custo USD por chamada distinguindo tokens em cache e fora do cache, com fallback do preço de cache para o preço de input — `src/tally.ts` · `calculateUsdCost`
✓ Agrega custo por modelo sobre uma lista de chamadas com resolver de preço assíncrono — `src/tally.ts` · `tallyCosts`
✓ Baixa o catálogo de preços do LiteLLM com cache em disco, TTL de 7 dias, ETag/304 e validação por SHA-256 do catálogo — `src/node/litellm.ts` · `loadLiteLlmCatalog`
✓ Converte o catálogo do OpenRouter (preços como strings USD-por-token) em mapa de preços com cache em memória por chave de API — `src/node/openrouter.ts` · `openRouterPricingMapFromCatalog`
✓ Tenta o ID exato do modelo e depois a versão sem prefixo de provedor ao resolver preços — `src/model-id.ts` · `modelIdCandidates`
✓ Rejeita uso ambíguo de cache sem contagem explícita de input não-cacheado antes de precificar — `src/tally.ts` · `checkCacheUsage`

### tencentcloud/cubesandbox — descartar

- Código: 5025 arquivos, 70 KB; linguagens: go 1092 arq., rs 451 arq., sh 239 arq., tsx 49 arq., h 41 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: o zylos executa código localmente (Docker/WASM/WSL2/Landlock/Seatbelt) sem micro-VMs. O único padrão com alguma semelhança conceitual é o supervisor fail-closed de tarefas críticas, mas o F20 já cobre supervisor/serviço do sistema com desenho próprio.
- Já no plano: F17 (17.1–17.12, escada de executores), 32.5 (sandbox nativo do SO) e F20 (daemon/supervisor 20.1) já cobrem a execução sandboxada sem precisar de Firecracker nem API E2B

✓ Servidor API de sandbox compatível com E2B em Rust/axum, com autenticação por Bearer/X-API-Key e callback de autorização HTTP — `CubeAPI/src/main.rs` · `auth_callback_url`
✓ API expõe handlers de sandboxes, snapshots, templates e volumes — `CubeAPI/src/handlers/mod.rs` · `sandboxes`
✓ Daemon no hóspede (envd) que roda servidor HTTP com estado de runtime, resolução de usuário via /etc/passwd e autenticação Basic — `cube-envd/src/runtime.rs` · `RuntimeStateStore`
✓ Supervisor fail-closed com máquina de estados de ciclo de vida (Booting→Listening→Ready→Draining→Stopped) e verificação de prontidão via getsockopt no listener — `cube-envd/src/server.rs` · `Supervisor`
✓ Agente dentro da micro-VM (derivado de kata-containers) que roda como PID 1, faz montagens, cgroups e serve gRPC/ttrpc sobre vsock — `agent/src/main.rs` · `start_sandbox`
✓ Egress de rede via OpenResty/Nginx com Lua para política, auditoria e redação de dados — `CubeEgress/lua/policy.lua` · `policy`
✓ Motor de armazenamento de volumes/snapshots por XFS reflink e S3, com trait Engine e factory — `cubecow/src/lib.rs` · `ReflinkEngine`
✓ CLI compatível com flags legadas do Go (parse manual de -port, -isnotfc) para o daemon de dados — `cube-envd/src/cli.rs` · `try_parse_from_compat`

### vercel-labs/opensrc — descartar

- Código: 85 arquivos, 33 KB; linguagens: rs 18 arq., js 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A ideia de dar ao agente acesso ao código-fonte de dependências como contexto poderia inspirar uma ferramenta, mas o mecanismo (clone+cache) é simples e o plano já cobre ferramentas de código e contexto (F27B, F30, 35.8). Nada estrutural reaproveitável.
- Já no plano: não

✓ CLI com subcomandos fetch/path/list/remove/clean que baixa código-fonte de pacotes para cache — `packages/opensrc/cli/src/main.rs` · `Commands`
✓ Detecta registro por prefixo (npm:, pypi:, cargo:) e resolve pacote em npm/PyPI/crates — `packages/opensrc/cli/src/core/registries/mod.rs` · `parse_package_spec`
✓ Resolve URL de clone com token embutido para GitHub/GitLab/Bitbucket, com testes contra confusão de host — `packages/opensrc/cli/src/core/registries/mod.rs` · `authenticated_clone_url`
✓ Normaliza URLs de repositório removendo .git, /tree/ e /blob/ — `packages/opensrc/cli/src/core/registries/mod.rs` · `normalize_repo_url`
✓ Cache em disco com lista persistida de entradas de pacotes e repositórios — `packages/opensrc/cli/src/commands/clean.rs` · `list_sources`
✓ Wrapper npm que escolhe binário nativo por plataforma/arquitetura (inclui musl) — `packages/opensrc/bin/opensrc.js` · `getBinaryName`
✓ Postinstall baixa binário de release e verifica checksum SHA-256 — `packages/opensrc/scripts/postinstall.js` · `verifyChecksum`
✓ CI sincroniza versão entre package.json e Cargo.toml — `packages/opensrc/scripts/check-version-sync.js` · `packageSection`

### yzhangchuck/sentinel — descartar

- Código: 24 arquivos, 118 KB; linguagens: py 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — a ideia de compactar contexto antes do provedor já está coberta pelo item 35.8 (poda de resultados/compactação em 3 camadas) e a base RAG local do zylos é ONNX/sqlite-vec (F22); isto é um protótipo Python acoplado a Qwen2 com CUDA.
- Já no plano: 35.8, 35.7, F22 (22.1–22.3)

✓ Compressor de texto que usa um modelo Qwen2.5-0.5B com patch de atenção para pontuar sentenças por importância — `attention_compressor.py` · `AttentionCompressor`
✓ Faz monkey-patch do forward de todas as camadas Qwen2Attention para capturar atenção da última linha via canal lateral — `probe/qwen2_probe.py` · `patch_qwen2_attention_for_probe`
✓ Mantém buffers GPU com máscaras por sentença e acumulador de features por camada/cabeça — `probe/state.py` · `ProbeState`
✓ Kernel Triton opcional para QK da última linha com softmax bloqueado e média por sentença; caminho padrão é torch/cuBLAS — `probe/kernels/fused_probe.py` · `fused_probe_layer`
✓ Converte detector sklearn (regressão logística + scaler) para Linear em torch para inferência em GPU — `attention_compressor.py` · `_build_torch_detector_from_sklearn`
✓ API pública de compressão única e em lote com taxa de compressão alvo — `attention_compressor.py` · `compress_batch`
✓ Demos dependem de um detector .pkl que não está no repositório (precisa baixar separadamente) — `demo_attention_compression.py` · `main`

### z-lab/dflash — descartar

- Código: 11 arquivos, 79 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa laço de geração especulativa com modelo rascunho, verificação por rejeição e aceitação por bloco, retornando estatísticas (TTFT, tokens por segundo, comprimentos de aceitação) — `dflash/model.py` · `dflash_generate`
✓ Amostragem por rejeição que compara probabilidades do alvo e do rascunho e calcula token bônus residual — `dflash/model.py` · `_rejection_sample`
✓ Extração de estados ocultos de camadas intermediárias do modelo alvo como característica de contexto para o rascunho — `dflash/model.py` · `extract_context_feature`
✓ Porta da mesma mecânica para MLX (Apple Silicon), com quantização opcional do rascunho em 4/8 bits e geração em streaming — `dflash/model_mlx.py` · `stream_generate`
✓ Camada de decodificador variante DFlash2 com convolução causal dinâmica agrupada e seletor de candidatos via codebook de predecessor/sucessor — `dflash/model_mlx.py` · `GroupedDynamicCausalConv`
✓ CLI de inferência e benchmark com três backends (transformers, mlx, openai) medindo aceleração contra o baseline greedy — `dflash/cli.py` · `main`
✓ Benchmark com datasets fixos (gsm8k, math500, humaneval, mbpp, mt-bench) e histograma de comprimentos de aceitação — `dflash/benchmark.py` · `load_and_process_dataset`
✓ Modelos rascunho próprios (DFlashDraftModel, DFlash2DraftModel) carregados pela arquitetura declarada na config do HF — `dflash/benchmark.py` · `load_transformers_models`

### bogdan/auto-qa-generation — indisponível

repositório inexistente ou privado

### ex-pai/personal_ai_infrastructure — indisponível

repositório inexistente ou privado

### labs/pdfcn — indisponível

repositório inexistente ou privado

### to/marker — indisponível

repositório inexistente ou privado

### to/surya — indisponível

repositório inexistente ou privado

### tools/stirling-pdf — indisponível

repositório inexistente ou privado
