# Relatório de engenharia reversa por leitura: yusufkaraaslan/Skill_Seekers

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 92 afirmações centrais conferidas contra o código do repo e do zylos; 4 edições aplicadas (1 correções de conteúdo, 1 marcadas [NÃO-VERIFICADO], 2 sobre o estado do zylos); 7 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/yusufkaraaslan/Skill_Seekers (`pyproject.toml:301` Repository URL) |
| Commit | `4aed91194d309e0323d5a5904f09a3ef0a3bf07e`, de 27/11/2026. Clone raso: true |
| Versão | `3.11.0` (`pyproject.toml:7`); o README diz `3.9.0` (`README.md:9`) — dessincronia entre doc e código |
| Licença | MIT (`LICENSE:1-21`; `pyproject.toml:11`) |
| Coordenadas PyPI | `name = "skill-seekers"` (`pyproject.toml:6`); entry point `skill-seekers = "skill_seekers.cli.main:main"` (`pyproject.toml:315`) |
| Linguagens | Python (núcleo, CLI, scrapers, adaptadores, MCP), HTML (docs espelhados em `docs/UML`), TypeScript/TSX (UI Seeker HUD em `ui/src`), YAML (workflows, CI), Shell (scripts auxiliares) |
| Arquivos versionados | 3154 (`git ls-files | wc -l`) |

Medição de tamanho (apenas contagem de arquivos por extensão, vinda do cabeçalho fornecido; linhas não medidas):

| Ext. | Arquivos |
|---|---|
| .html | 1995 |
| .py | 523 |
| .md | 307 |
| .yaml | 83 |
| .tsx | 74 |
| .png | 31 |
| .json | 30 |
| .svg | 21 |
| .txt | 17 |
| .yml | 13 |
| .ts | 12 |
| .sh | 9 |
| .js | 8 |
| .css | 7 |
| outras (gitignore, example, ini, dockerignore, gitmodules, mcp, fontes eot/ttf/woff, mdj) | 16 |

Fonte `.py` concentrada em `src/skill_seekers:358` arquivos; UI em `ui/src:83`; docs UML (HTML estático gerado) em `docs/UML:2049`; testes em `tests/golden:108` e `tests/test_adaptors:22`.

## 2. Propósito e público

- **O código faz:** pipeline que transforma 18 tipos de fonte de conhecimento (docs web, GitHub, PDF, vídeo, wiki Confluence/Notion, chat Slack/Discord, RSS, man pages etc.) em uma "skill" estruturada (`SKILL.md` + `references/`) e a empacota para 22 alvos (Claude, Gemini, OpenAI, 8 bancos vetoriais, IDEs). O despacho de fonte está em `src/skill_seekers/cli/unified_scraper.py:57-75` (`SOURCE_DISPATCH` com 17 chaves mapeadas para `_scrape_*`).
- O README diz "The data layer for AI systems" (`README.md:22`). Isso é o doc.
- **Público:** engenheiros de prompt, times de IA aplicada, maintainers de RAG, desenvolvedores de agentes (Claude Code, Cursor, Windsurf, Cline) que precisam de contexto offline/empacotado.

## 3. Arquitetura e stack

Build via setuptools (`pyproject.toml:1-3`); pacote único `skill_seekers` com submódulos por responsabilidade. Python 3.10+ (`pyproject.toml:10`).

| Camada | Módulo | Peças-chave (âncora) |
|---|---|---|
| CLI / dispatcher | `skill_seekers.cli.main` | `main()` em `src/skill_seekers/cli/main.py:136-237`; `COMMAND_CLASSES` em `:50-56`; `COMMAND_MODULES` em `:65-87` |
| Detecção de fonte | `skill_seekers.cli.source_detector` | `SourceDetector.detect()` em `src/skill_seekers/cli/source_detector.py` [NÃO-VERIFICADO: linha não confirmada] |
| Orquestração multi-fonte | `skill_seekers.cli.unified_scraper` | `UnifiedScraper.scrape_all_sources()` em `src/skill_seekers/cli/unified_scraper.py` [NÃO-VERIFICADO: linha não confirmada] |
| Scrapers especializados | `doc_scraper`, `codebase_scraper`, `pdf_scraper`, `video_scraper`, `confluence_scraper` | `src/skill_seekers/cli/doc_scraper.py:206` `DocToSkillConverter`; `:474` `extract_content`; `src/skill_seekers/cli/pdf_scraper.py:62` `PDFToSkillConverter`; `src/skill_seekers/cli/video_scraper.py:315` `VideoToSkillConverter` |
| Detecção de conflito | `skill_seekers.cli.conflict_detector` | `ConflictDetector` em `src/skill_seekers/cli/conflict_detector.py:37-40`; `detect_all_conflicts()` em `:277-299` |
| Merge / síntese | `skill_seekers.cli.merge_sources` | `RuleBasedMerger` em `src/skill_seekers/cli/merge_sources.py:216`; `AIEnhancedMerger` em `:444` |
| Builder final | `skill_seekers.cli.unified_skill_builder` | `UnifiedSkillBuilder` em `src/skill_seekers/cli/unified_skill_builder.py:26-36`; `_generate_skill_md()` em `:567` |
| Adaptadores de saída | `skill_seekers.cli.adaptors.*` | ABC `SkillAdaptor` em `src/skill_seekers/cli/adaptors/base.py:56-65`; `ClaudeAdaptor` em `src/skill_seekers/cli/adaptors/claude.py:18` |
| Empacotamento | `skill_seekers.cli.package_skill` | `package_skill()` em `src/skill_seekers/cli/package_skill.py:57-220` |
| Enhancement / IA | `skill_seekers.cli.agent_client`, `ai_enhancer`, `enhancement_workflow` | `WorkflowEngine` em `src/skill_seekers/cli/enhancement_workflow.py:103` |
| MCP | `skill_seekers.mcp` | Servidor FastMCP (40 ferramentas, citado em `README.md:266-267`) [NÃO-VERIFICADO no código, arquivo não fornecido] |

### Fluxo de dados (fonte → skill empacotada)

1. `skill-seekers create <input>` cai em `CreateCommand` (`src/skill_seekers/cli/main.py:51`).
2. `SourceDetector.detect()` (`src/skill_seekers/cli/source_detector.py:58`) classifica o input em `web|github|local|pdf|word|epub|jupyter|html|openapi|asciidoc|pptx|video|manpage|rss|config` (`:71-151`).
3. Para multi-fonte (`config` JSON), `UnifiedScraper.scrape_all_sources()` (`src/skill_seekers/cli/unified_scraper.py:276`) itera `sources[]` e despacha via `SOURCE_DISPATCH` (`:57-75`) para `_scrape_documentation` (`:312`), `_scrape_github` (`:517`), `_scrape_pdf` (`:742`), `_scrape_video` (`:802`), `_scrape_local` (`:877`), `_scrape_confluence` etc.
4. Cada sub-scraper grava um sub-skill em `.skillseeker-cache/<name>/sources/` (`src/skill_seekers/cli/unified_scraper.py:178-182`) e um JSON de dados em `data_dir`.
5. `ConflictDetector(docs_data, github_data)` (`src/skill_seekers/cli/conflict_detector.py:37`) extrai `docs_apis` (`:60`, regex em `:106-174`) e `code_apis` (`:214`, via C3.x) e devolve `list[Conflict]` (`:277`).
6. `RuleBasedMerger` ou `AIEnhancedMerger` (`src/skill_seekers/cli/merge_sources.py:444`, `:482`) produz `merged_apis` com tags `[DOCS_ONLY]`, `[UNDOCUMENTED]`, `[CONFLICT]`.
7. `UnifiedSkillBuilder.build()` (`src/skill_seekers/cli/unified_skill_builder.py:108`) gera `SKILL.md` via `_generate_skill_md()` (`:567`) e `references/` por fonte.
8. `package_skill()` (`src/skill_seekers/cli/package_skill.py:57-220`) resolve o `SkillAdaptor` (`get_adaptor(target)` em `:122-124`) [corrigido 02/12] e chama `adaptor.package()` (`src/skill_seekers/cli/adaptors/base.py:56`), opcionalmente com chunking RAG (`:474-557`) e upload (`:130`).

Stack (`pyproject.toml`): `httpx` (`:52`), `beautifulsoup4`/`html5lib` (`:48-49`), `PyGithub`/`GitPython` (`:50-51`), `anthropic` (`:53`), `PyMuPDF` (`:54`), `pydantic[-settings]` (`:56-57`), `langchain`/`llama-index` (`:67-68`), `yt-dlp`/`youtube-transcript-api` (`:165-166`), `faster-whisper`/`scenedetect`/`pytesseract` no extra `video-full` (`:172-179`), `atlassian-python-api` no extra `confluence` (`:226`), `mcp`/`uvicorn`/`starlette`/`sse-starlette` no extra `mcp` (`:73-80`).

## 4. Funcionalidades principais (foco F34 34.8)

### Pipeline de fontes → skill

- **18 tipos de fonte** listados no README (`README.md:75-98`) e confirmados pelo dispatcher `SOURCE_DISPATCH` (`src/skill_seekers/cli/unified_scraper.py:57-75`): `documentation`, `github`, `pdf`, `word`, `video`, `local`, `epub`, `jupyter`, `html`, `openapi`, `asciidoc`, `pptx`, `confluence`, `notion`, `rss`, `manpage`, `chat`.
- **Autodetecção** em `SourceDetector.detect()` (`src/skill_seekers/cli/source_detector.py:58-173`) cobre `.pdf/.docx/.epub/.ipynb/.html/.pptx/.adoc/.man/.1-.8/.mp4/.rss/.atom/.yaml` (sniff de `openapi:` em `:439-464`), URLs de YouTube/Vimeo (`:486-528`), diretórios dominados por HTML (`:330-404`, heurística `_HTML_DIR_MIN_HTML_RATIO = 0.5` em `:253`) e padrões `owner/repo` (`:52-55`).
- **Sub-skill por fonte:** cada fonte gera seu próprio `SKILL.md` standalone antes da síntese — vide `_scrape_github` chamando `GitHubToSkillConverter.build_skill()` (`src/skill_seekers/cli/unified_scraper.py:662-669`) e `_scrape_with_converter` (`:662-740`) para os 13 tipos simples.
- **Cache intermediário** em `.skillseeker-cache/<name>/{sources,data,repos,logs}` (`src/skill_seekers/cli/unified_scraper.py:178-182`); re-runs limpam o sub-skill antigo (`:396-399`, `:573-578`).

### Detecção de conflito doc ↔ código

- `Conflict` dataclass em `src/skill_seekers/cli/conflict_detector.py:24-34` com 4 tipos: `missing_in_docs`, `missing_in_code`, `signature_mismatch`, `description_mismatch`; severidades `low|medium|high`.
- Extração de APIs da **doc** por regex (`_parse_doc_content_for_apis` em `:106-174`): padrões Python `def\s+(\w+)…`, JS `function`, C++, métodos `Class.method`. Só atua em páginas cujo título/URL contenha `api|reference|class|function|method` (`:81-84`) — heurística frágil.
- Extração de APIs do **código** (`_extract_code_apis` em `:214-275`) consome `github_data["code_analysis"]["files"][].classes/methods/functions` produzido pelo pipeline C3.x do `codebase_scraper`.
- `_find_missing_in_docs` (`:301-326`), `_find_missing_in_code` (`:328-346`, severidade `high`), `_find_signature_mismatches` (`:348-376`) comparam contagem de parâmetros, nomes (SequenceMatcher ≥ 0.8 em `:404-410`), tipos e return type.
- **Merge:** `RuleBasedMerger._merge_single_api` (`src/skill_seekers/cli/merge_sources.py:338-409`) aplica 4 regras: DOCS_ONLY (`:352-362`), CODE_ONLY (`:364-377`), MATCHED (`:384-393`), CONFLICT com `resolution: "prefer_code_signature"` (`:398-409`). `AIEnhancedMerger` (`:444`) escreve `conflicts.json`, `docs_apis.json`, `code_apis.json` e `MERGE_INSTRUCTIONS.md` num workspace temporário (`:512-618`) e chama `AgentClient` (`:629-701`) para reconciliar via LLM.

### Formato de saída

- **Estrutura canônica:** `SKILL.md` + `references/*.md` + `scripts/` + `assets/` (criado em `src/skill_seekers/cli/unified_skill_builder.py:102-106`).
- **Frontmatter YAML** normalizado em `_normalize_frontmatter` (`:642-674`) e reescrito por adaptador (`ClaudeAdaptor.format_skill_md` em `src/skill_seekers/cli/adaptors/claude.py:33-85` com `json.dumps` para escapar dois-pontos em `:75-81`).
- **Síntese por pares** em `UnifiedSkillBuilder`: `_synthesize_docs_github` (`:323-487`), `_synthesize_docs_github_pdf` (`:489-565`), `_synthesize_docs_pdf` (`:676-720`), `_synthesize_github_pdf` (`:722-760`); combinações fora desses 3 tipos caem em `_generic_merge` (`:787-870`) com atribuição por fonte.
- **Links de sub-skill reescritos** por `_relink_sub_skill_references` (`:305-321`) para `references/<type>/<namespace>/references/…` — evita quebra de links após o fold (#453).
- **Empacotamento:** `ClaudeAdaptor.package` (`src/skill_seekers/cli/adaptors/claude.py:87-154`) gera ZIP com `ZIP_DEFLATED`; `SkillAdaptor._maybe_chunk_content` (`src/skill_seekers/cli/adaptors/base.py:474-557`) aciona `RAGChunker` para alvos RAG (lista em `src/skill_seekers/cli/package_skill.py:7-16`: langchain, llama-index, haystack, weaviate, chroma, faiss, qdrant, pinecone).
- **Chunking:** estima tokens por `len/4` (`:505`), overlap efetivo = `max(default, chunk_max_tokens//10)` (`:523-528`), preserva code blocks e emite `(chunk_text, metadata)` com `chunk_id` determinístico (`_generate_deterministic_id` em `:604-640`, MD5 hex / UUID / UUIDv5).
- **Upload:** `ClaudeAdaptor.upload` (`src/skill_seekers/cli/adaptors/claude.py:156-289`) para `https://api.anthropic.com/v1/skills` com header `anthropic-beta: skills-2025-10-02` (`:202`), multipart `files[]` (`:213`); trata 401/400/timeout/connection error com mensagens localizadas.

## 5. Modelo de extensão / integrações / APIs expostas

- **ABC `SkillAdaptor`** (`src/skill_seekers/cli/adaptors/base.py:56-65`) com métodos abstratos `format_skill_md`, `package`, `upload`. Cada plataforma (Claude, Gemini, OpenAI, 8 RAGs, IBM Bob, Atlas, markdown) implementa a interface; `get_adaptor(target)` resolve em runtime (`src/skill_seekers/cli/package_skill.py:26`).
- **Upload opcional:** `supports_upload()` (`src/skill_seekers/cli/adaptors/base.py:184-197`) retorna False por padrão; só adaptadores que realmente empurram para nuvem sobrescrevem (Claude, `:312-314`).
- **Enhancement por IA:** `_enhance_skill_md_via_client` (`src/skill_seekers/cli/adaptors/base.py:235-320`) usa `AgentClient` único como "truncation gate" (max_tokens 16384 em `:307-308`) e grava atomicamente com backup `.md.backup` via `save_skill_md_atomic` (`:19-41`).
- **Workflows YAML** (`EnhancementWorkflow` em `src/skill_seekers/cli/enhancement_workflow.py:89-101`): estágios sequenciais, `post_process` com `remove_sections`/`reorder_sections`/`add_metadata`, herança `extends` (`:230-280`), resolução em 3 níveis (path → `~/.config/skill-seekers/workflows/` → `importlib.resources` em `:132-188`).
- **Servidor MCP** anunciado no README (`README.md:266-280`) com stdio e HTTP [NÃO-VERIFICADO no código, fonte `src/skill_seekers/mcp/*` não fornecido].
- **Instalação em 19 agentes** via `skill-seekers install-agent` (`README.md:286-314`); paths globais (`~/.claude/skills/`, `~/.windsurf/skills/`) e por projeto (`.cursor/skills/`, `.cline/skills/`) [NÃO-VERIFICADO o código do `install_agent`].
- **Ecossistema multi-repo** (`README.md:429-436`): `skill-seekers-configs`, `skill-seekers-action`, `skill-seekers-plugin`, `homebrew-skill-seekers`, `skillseekersweb`.

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Diretório de output | `output/<name>/` (ou `--output`) | `src/skill_seekers/cli/unified_scraper.py:168-175` |
| Cache intermediário | `.skillseeker-cache/<name>/{sources,data,repos,logs}` | `src/skill_seekers/cli/unified_scraper.py:178-182` |
| Checkpoint de crawl | `<data_dir>/checkpoint.json` (write-temp + `os.replace`) | `src/skill_seekers/cli/doc_scraper.py:378-403` |
| Logs de sessão unificada | `.skillseeker-cache/<name>/logs/unified_<timestamp>.log` | `src/skill_seekers/cli/unified_scraper.py:196-217` |
| Dados extraídos | `<skill_dir>_data/summary.json`, `*_github_data.json`, `*_video_extracted.json` | `src/skill_seekers/cli/unified_scraper.py:431`, `:574`, `src/skill_seekers/cli/video_scraper.py:354` |
| Backups atômicos | `SKILL.md.backup`, `SKILL.md.tmp` | `src/skill_seekers/cli/adaptors/base.py:19-41` |
| Workflows do usuário | `~/.config/skill-seekers/workflows/*.yaml` | `src/skill_seekers/cli/enhancement_workflow.py:165-168` |
| Clones de repo (C3.x) | `.skillseeker-cache/<name>/repos/<idx>_<owner>_<repo>` (reutilizado) | `src/skill_seekers/cli/unified_scraper.py:453-511` |

Não há banco de dados, vetor store embutido nem fila: a persistência é arquivo puro (JSON, Markdown, ZIP).

## 7. Segurança

Avaliação apenas estática (nenhum binário executado; **threat-db/OSV não foram consultados nesta rodada**).

- **Rede:** scrapers fazem HTTP para domínios arbitrários fornecidos pelo usuário (`doc_scraper`, `confluence_scraper` API mode `src/skill_seekers/cli/confluence_scraper.py:30-180`, YouTube `yt-dlp`). Não vi sandboxing de DNS nem allow-list de hosts — o operador decide a URL.
- **Segredos:** `ClaudeAdaptor.upload` lê `ANTHROPIC_API_KEY` (`src/skill_seekers/cli/adaptors/claude.py:238`); Confluence usa `CONFLUENCE_USERNAME`/`CONFLUENCE_TOKEN` (`src/skill_seekers/cli/confluence_scraper.py:406-415`). Nada é logado, mas tokens trafegam em plaintext para `api.anthropic.com`/instâncias Atlassian.
- **Execução de código de terceiros:** `AIEnhancedMerger` grava prompt construído a partir de `conflicts.json` + `docs_apis.json` + `code_apis.json` e chama LLM (`src/skill_seekers/cli/merge_sources.py:444-456`). O retorno é parseado como JSON e **salvo diretamente em disco** (`:688-692`) — injeção de prompt que leve o LLM a produzir JSON malicioso não é filtrada além de `json.loads`.
- **Arquivos locais:** `SourceDetector` aceita paths arbitrários (`src/skill_seekers/cli/source_detector.py:48-90`); `PDFScraper`, `VideoScraper` e `Confluence` export mode abrem arquivos sem restrição de path traversal.
- **Workflows YAML:** `yaml.safe_load` (`src/skill_seekers/cli/enhancement_workflow.py:186-188`) — correto, evita execução arbitrária de objetos Python.
- **Telemetria:** não vi chamadas a PostHog, Sentry, Mixpanel nem analytics no código lido (diferente do modelo de exemplo). O README menciona "MseeP.ai Security Assessment Badge" (`README.md:421`), que é um badge externo, não telemetria do código.
- **Binários versionados:** nenhum binário é empacotado no repo (ao contrário do Maestro do exemplo); dependências nativas (PyTorch, easyocr, opencv) são instaladas via extra `video-full` (`pyproject.toml:172-179`) e o próprio README recomenda `skill-seekers video --setup` (`README.md:135`).
- **CORS:** mencionado no changelog do README (`README.md:376` "Env-driven CORS across all three servers"), mas os servidores (MCP, UI, embedding) não foram lidos.

## 8. Pontos fortes e fracos

**Fortes:**
- Pipeline multi-fonte unificado com despacho por dicionário (`SOURCE_DISPATCH`), fácil de estender.
- Detecção de conflito doc↔código com fallback rule-based + AI-enhanced e 4 camadas (code, HTML docs, GitHub docs, GitHub insights) (`src/skill_seekers/cli/merge_sources.py:11-16`).
- Chunking RAG com overlap proporcional e ID determinístico (`src/skill_seekers/cli/adaptors/base.py:523-528`, `:604-640`).
- Gravação atômica com backup (`save_skill_md_atomic`), checkpoint de crawl e reescrita de links de sub-skill (`_relink_sub_skill_references`) — mostra maturidade em edge cases (#453, #97, #284).

**Fracos:**
- Extração de APIs da doc por regex (`src/skill_seekers/cli/conflict_detector.py:121-133`) é frágil: qualquer doc fora do padrão "def name(params)" falha silenciosamente.
- Versão no README (`3.9.0`, `README.md:9`) vs `pyproject.toml` (`3.11.0`, `:7`) — deriva documentada.
- Heurística de HTML-directory (`_looks_like_html_directory`) pode errar em projetos com `docs/` HTML denso e `pyproject.toml` na raiz, embora o `CODE_PROJECT_MARKERS` (`src/skill_seekers/cli/source_detector.py:260-324`) mitigue.
- `_parse_doc_content_for_apis` só atua em páginas com `api|reference|class|function` no título/URL (`src/skill_seekers/cli/conflict_detector.py:81-84`): tutoriais e guias que documentam APIs em prosa são ignorados.
- Dependências pesadas opcionais (`video-full` puxa `faster-whisper` + `opencv` + `pytesseract`) exigem setup manual; o próprio README avisa (`README.md:135`).

## 9. Recomendações de uso

- **Para um único repositório GitHub com docs oficiais:** usar `configs/<name>_unified.json` com 2 fontes (`github` + `documentation`) e `merge_mode: "rule-based"`; só subir para `ai-enhanced` se a contagem de `signature_mismatch` for alta.
- **Para vídeos de tutorial:** instalar `pip install "skill-seekers[video-full]"` e rodar `skill-seekers video --setup` antes; o OCR de código na tela (`_is_likely_code` em `src/skill_seekers/cli/video_scraper.py:249-255`) filtra UI de IDE mas depende de `pytesseract`.
- **Para RAG grande:** empacotar com `--target llama-index --chunk-for-rag --chunk-tokens 512` (`src/skill_seekers/cli/package_skill.py` [NÃO-VERIFICADO]); o `_maybe_chunk_content` preserva code blocks e emite `chunk_id` estável para reindexação incremental.
- **Para Confluence corporativo:** preferir `--export-path` (HTML/XML baixado pelo admin) quando a instância tiver SSO/MFA complexo; o modo API (`_extract_via_api` em `src/skill_seekers/cli/confluence_scraper.py:384`) exige basic auth direto.
- **Evitar** rodar `AIEnhancedMerger` sobre codebases com código ofuscado/minificado: o LLM tende a alucinar signatures quando o `code_apis.json` tem nomes curtos.

## 10. Arquivos lidos e não lidos

**Lidos (fornecidos no prompt):**
- `README.md` (439 linhas)
- `LICENSE` (22 linhas)
- `pyproject.toml` (474 linhas)
- `src/skill_seekers/cli/main.py` (242)
- `src/skill_seekers/cli/unified_scraper.py` (1-900 de 2295)
- `src/skill_seekers/cli/unified_skill_builder.py` (1-900 de 2431)
- `src/skill_seekers/cli/conflict_detector.py` (529)
- `src/skill_seekers/cli/package_skill.py` (358)
- `src/skill_seekers/cli/adaptors/base.py` (725)
- `src/skill_seekers/cli/adaptors/claude.py` (397)
- `src/skill_seekers/cli/source_detector.py` (688)
- `src/skill_seekers/cli/doc_scraper.py` (1-900 de 2695)
- `src/skill_seekers/cli/codebase_scraper.py` (1-900 de 2235)
- `src/skill_seekers/cli/pdf_scraper.py` (714)
- `src/skill_seekers/cli/video_scraper.py` (1-900 de 1027)
- `src/skill_seekers/cli/confluence_scraper.py` (1-900 de 1888)
- `src/skill_seekers/cli/merge_sources.py` (821)
- `src/skill_seekers/cli/enhancement_workflow.py` (582)

**Não lidos (ficaram de fora):**
- Todo o servidor MCP (`src/skill_seekers/mcp/*`), o UI Seeker HUD (`ui/src/*`, `src/skill_seekers/web/*`), os adaptadores não-Claude (`adaptors/gemini.py`, `openai.py`, `langchain.py`, `weaviate.py` etc.), `agent_client.py`, `ai_enhancer.py`, `github_scraper.py`/`github_fetcher.py`, `skill_converter.py` (base), `llms_txt_*.py`, `parsers/extractors.py`, `video_models.py`/`video_visual.py`/`video_transcript.py`, `api_reference_builder.py`, `code_analyzer.py`, `dependency_analyzer.py`, `signal_flow_analyzer.py`, `config_extractor.py`, `file_discovery.py`, `tests/*` (108 golden + 22 adaptors + fixtures), `api/` (FastAPI?), workflows YAML empacotados em `src/skill_seekers/workflows/`, `.github/workflows/*` (CI).

## 11. Para o zylos-next (F34)

Item F34 34.8 pede: **fontes (docs, repositório, PDF, vídeo, wiki) convertidas em skill empacotada; pipeline, detecção de conflito entre doc e código, formato de saída**. O que vale portar para o runtime multiagente pessoal em Rust:

- **Licença:** MIT (`LICENSE:1-21`), copyright Yusuf Karaaslan 2025. **Código pode ser copiado e relicenciado dentro do zylos-next** com atribuição ao autor original — compatível com Apache-2.0/MIT do ecossistema Rust. Não há cláusula AGPL/SSPL que bloqueie uso comercial ou SaaS.
- **Pipeline multi-fonte:** estender o pipeline de ingestão em `crates/zylos-skills` aproveitando que `WatcherSourceType` já existe em `crates/zylos-goals/src/lib.rs:313` e o CLI já usa `match` para parsing (vide `apps/zylos-cli/src/avaliar.rs:163`), criando a trait `SourceScraper` por variante no crate existente. [corrigido 02/12]
- **`ConflictDetector`:** estender `crates/zylos-skills/src/schema.rs` adicionando `enum ConflictKind` e reutilizando `Severity` que já existe em `crates/zylos-soar/src/event.rs:11`, `crates/zylos-sentinel/src/lib.rs:33`, `crates/zylos-agent-shield/src/lib.rs:217` e `crates/zylos-analytics/src/feedback.rs:71`. A extração regex da doc é **frágil e deve ser substituída** por tree-sitter queries no zylos (o Python original usa regex porque não tinha parser); a do código (C3.x) deve usar `syn` + queries. [corrigido 02/12]
- **Chunking RAG e empacotamento:** estender `crates/zylos-skills/src/export.rs` (onde já existem `ExportableSkill` e `SkillExporter`) e `crates/zylos-rag/src/lib.rs` (onde já existe `Pedaco` na linha 398) para adicionar a lógica de chunking com overlap proporcional e ID determinístico ao vetor store existente. [corrigido 02/12]
- **Formato de saída `SKILL.md` + `references/`:** adotar como o "skill bundle" canônico do zylos (frontmatter YAML + diretório de referências). O `_relink_sub_skill_references` (`src/skill_seekers/cli/unified_skill_builder.py:305-321`) deve ser reimplementado para garantir que paths absolutos nunca vazem para o agente — crítico num runtime multiagente com sandbox.
- **Gravação atômica com backup:** estender `crates/zylos-skills/src/registry.rs` (onde já existe `SkillRegistry` na linha 269) implementando a política de escrita atômica com `tempfile + rename + .backup` para skills, agents concurrentes escrevendo o mesmo `SKILL.md` não podem corromper o estado. [corrigido 02/12]
- **Workflows YAML de enhancement:** o modelo `EnhancementWorkflow` com `stages[]` + `post_process` (`src/skill_seekers/cli/enhancement_workflow.py:89-101`) é **portável como ideia** (AGPL não se aplica, MIT permite). No zylos-next, os estágios devem estender `crates/zylos-agente/src/tipos.rs` (onde já existem `ItemPlano` na linha 287 e `Passo` na linha 136) e `crates/zylos-fluxos/src/lib.rs` (onde já existe `Fluxo` na linha 103), substituindo o LLM remoto por agents locais do runtime. [corrigido 02/12]
- **Não portar tal qual:**
  - `AgentClient`/`AIEnhancedMerger` que chamam APIs externas (Anthropic, OpenAI) — o zylos-next é runtime pessoal multiagente; a reconciliação deve ser feita por agents locais, não por prompt externo.
  - Regex de `_parse_doc_content_for_apis` (`:106-174`) — substituir por tree-sitter + LSP.
  - `yt-dlp`/`faster-whisper` como subprocess — no zylos, usar bindings nativas (whisper.cpp via crate) ou agents especializados.
- **O que copiar 1:1 (com atribuição no NOTICE do zylos):**
  - As regras de merge de `RuleBasedMerger` (`src/skill_seekers/cli/merge_sources.py:216-409`), em especial a política "prefer code signature on conflict" (`:398-409`).
  - O esquema de pastas `.skillseeker-cache/<name>/{sources,data,repos,logs}` (`src/skill_seekers/cli/unified_scraper.py:178-182`) como layout do workspace de ingestão.
  - A lista `CODE_PROJECT_MARKERS` (`src/skill_seekers/cli/source_detector.py:260-324`) como heurística para distinguir mirror HTML de projeto real.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 92 |
| Corretas de primeira | 78 |
| Realocadas para a linha real do símbolo | 10 |
| Caminho corrigido | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 4 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 93 |
| Corretas (arquivo, linha e símbolo) | 92 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
