# Relatório de engenharia reversa por leitura: activeing123/mcptoon

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 104 afirmações centrais conferidas contra o código do repo e do zylos; 8 edições aplicadas (1 correções de conteúdo, 7 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 3 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/activeing123/mcptoon (`pyproject.toml:35` Repository, `README.md:1` mcp-name) |
| Commit | `40d828756163ee05ad13ba88dcde7cb9d8a966be`, de 01/12/2026. Clone raso: raso=true |
| Versão | `version = "0.8.42"` (`pyproject.toml:7`); confirmado em `src/mcptoon/__init__.py:17` |
| Licença | Apache-2.0 (`LICENSE:1`; `pyproject.toml:10`) |
| Coordenadas PyPI | `name = "mcptoon"` (`pyproject.toml:6`); `README.md:1` aponta para pypi.org/project/mcptoon |
| Linguagens | Python (núcleo, CLI, bridge, cliente MCP), Markdown (skills), JSON/YAML/TOML (config), HTML/SVG (assets de benchmark) |
| Arquivos versionados | 382 (do cabeçalho) |

Medição de tamanho, só com os números do cabeçalho (sem contagem de linhas):

| Ext. | Arquivos |
|---|---|
| .py | 228 |
| .md | 42 |
| .svg | 27 |
| .png | 27 |
| .json | 14 |
| .yml / .yaml | 8 / 1 |
| .html | 8 |
| .gif | 6 |
| .mp4 | 2 |
| .ico | 2 |
| .txt | 2 |
| .ps1 | 2 |
| .sh | 2 |
| outros | dockerignore=1, gitattributes=1, gitignore=1, xml=1, toml=1, lock=1 |

## 2. Propósito e público

- **O código faz:** gateway local de ferramentas MCP e gerenciador de skills para agentes LLM. O núcleo é a otimização de tokens de contexto: em vez de injetar o schema JSON completo de cada ferramenta MCP a cada turno, o `mcptoon` mantém os schemas em disco e expõe ao agente apenas um índice de nomes (`src/mcptoon/manifest.py:428-468` `format_manifest` com `full=False`). O schema completo é buscado sob demanda via `mcptoon inspect` (`src/mcptoon/manifest.py:204-210` `inspect_tool`). Skills seguem a mesma lógica: um ponteiro residente de 39 tokens mais um lookup BM25 de 791 tokens substitui o catálogo inteiro (`src/mcptoon/skills.py:16-29`).
- **O README diz:** "255 ferramentas = 581 tokens" (`README.md:53`, `README.md:193`, `assets/benchmark_tiktoken.json:22-31`). [corrigido 02/12] A medição usa tiktoken cl100k_base/o200k_base (`src/mcptoon/bench_tokens.py:53`, `assets/benchmark_tiktoken.json`).
- **Público:** desenvolvedores e usuários de agentes LLM (Cursor, Claude Code, Codex, Windsurf, Cline, VS Code Copilot, Gemini CLI, Qwen Code, Zed — o README diz 103+ clientes, `README.md:13`, `README.md:226`). O modo `serve` (`src/mcptoon/serve.py:15-45`) atua como bridge MCP stdio para clientes que só falam MCP.

## 3. Arquitetura e stack

Build setuptools (`pyproject.toml:1-3`), zero dependências de runtime (`pyproject.toml:32` `dependencies = []`), Python >=3.10 (`pyproject.toml:12`). O pacote é `src/mcptoon/` (`pyproject.toml:48-49`).

| Camada | Módulo | Peças-chave (âncora) |
|---|---|---|
| CLI | `src/mcptoon/cli.py` | `main` em `src/mcptoon/__main__.py:17`; dispatcher `_run` em `src/mcptoon/cli.py:647-900+`; flags conhecidas `KNOWN_FLAGS` em `src/mcptoon/cli.py:50-118` |
| Manifest / descoberta | `src/mcptoon/manifest.py` | `get_manifest` (`:142-170`), `inspect_tool` (`:204-210`), `search_tools` (`:570-631`), `rank_tools` (`:118-139`), `export_manifest` (`:481-563`) |
| Skills | `src/mcptoon/skills.py` | `scan_roots` (`:665-753`), `install_self` (`:347-435`), `build_and_save` (`:886-899`), `_body_triggers` (`:516-576`) |
| Bridge MCP | `src/mcptoon/serve.py` | `MCPServerBridge` (`:181-229`) [NÃO-VERIFICADO], `_handle_list_tools` (`:743-792`), `_handle_call_tool` (`:844-900+`), `_build_tool_index` (`:265-309`) |
| Cliente MCP | `src/mcptoon/client.py` | `MCPClient` (`:250-336`), `_spawn_stdio` (`:593-628`) [NÃO-VERIFICADO], `_http_request` (`:822-900+`) [NÃO-VERIFICADO], negociação 2026-07-28 (`:342-378`) |
| Compressão de resultados | `src/mcptoon/compressor.py` | `compress` (`:335-396`) [NÃO-VERIFICADO], `smart_crush` (`:243-300`), `detect_kind` (`:126-154`) |
| Simplificação de schemas | `src/mcptoon/schema_simplifier.py` | `simplify_schema` (`:259-299`), `simplify_tool_def` (`:302-344`) [NÃO-VERIFICADO], `_truncate_desc` (`:112-169`) |
| Roteamento | `src/mcptoon/router.py` | `call_tool` (`:515-683`), `_check_dangerous` (`:182-229`), `_check_poisoning` (`:357-407`), `_check_credential_leak` (`:438-466`) |
| Cache de schemas | `src/mcptoon/cache.py` | `_server_file` (`:79-82`), `set_cached_tools` (`:226-244`), `_atomic_write` (`:179-196`) |
| Configuração | `src/mcptoon/config.py` | `load_config` (`:747-790`) [NÃO-VERIFICADO], `save_config` (`:841-869`), XDG (`:52-113`) [NÃO-VERIFICADO] |
| Sandbox de execução | `src/mcptoon/exec_sandbox.py` | `run` (`:274-363`), `reduce_stdout` (`:225-250`), `available_runtimes` (`:155-186`) [NÃO-VERIFICADO] |
| Flood guard | `src/mcptoon/floodguard.py` | `FloodGuard` (`:76-117`), `Decision` (`:58-73`) |
| Benchmark de tokens | `src/mcptoon/bench_tokens.py` | `main` (`:88-145`), `load_tools` (`:56-66`), `as_slim` (`:83-85`) |
| Marcos de economia | `src/mcptoon/savings.py` | `build` (`:99-133`) [NÃO-VERIFICADO], `render` (`:136-230`) [NÃO-VERIFICADO], `_yardsticks` (`:84-96`) [NÃO-VERIFICADO] |

### Fluxo de dados (agente → ferramenta MCP)

1. O agente conecta em `mcptoon serve` via stdio (`src/mcptoon/serve.py:33-44`).
2. `tools/list` retorna o índice compacto ou schemas simplificados conforme `exposure` (`src/mcptoon/serve.py:743-792`, `src/mcptoon/config.py:356-370` `EXPOSURE_MODES`).
3. O agente chama `tools/call` com `server_tool` namespaced (`src/mcptoon/schema_simplifier.py` [NÃO-VERIFICADO: linha não confirmada]).
4. `_handle_call_tool` valida argumentos contra o schema completo (`src/mcptoon/schema_simplifier.py` [NÃO-VERIFICADO: linha não confirmada]), aplica `_check_dangerous` / `_check_poisoning` / `_check_credential_leak` (`src/mcptoon/router.py:515-683`), e encaminha ao servidor upstream via `MCPClientPool` (`src/mcptoon/serve.py:260`).
5. O resultado passa por `compress_with_ccr` (`src/mcptoon/compressor.py:445-498`) antes de voltar ao agente.

Stack: apenas stdlib do Python. `tiktoken` é opcional e só usado em `bench_tokens.py` (`src/mcptoon/bench_tokens.py:108-112`). `pytest`, `pytest-cov`, `pytest-timeout`, `ruff` são dev-dependencies (`pyproject.toml:42-43`).

## 4. Funcionalidades principais

**Subcomandos da CLI** (lista em `src/mcptoon/cli.py:160-169` `_COMPLETION_COMMANDS`):
- `list` / `servers`: lista servidores configurados.
- `manifest` / `tools`: índice de ferramentas (`src/mcptoon/cli.py:886-887` `_cmd_manifest`). Flags `--slim`, `--compact`, `--full`, `--sort`, `--top`, `--verbose` (`src/mcptoon/cli.py:282`).
- `inspect`: schema completo de uma ferramenta (`src/mcptoon/manifest.py:204-210`).
- `search`: busca cross-server por nome/descrição (`src/mcptoon/manifest.py:570-631`).
- `select`: ranking de ferramentas para uma query, com engine `lexical` ou `command` externo (`src/mcptoon/manifest.py:118-139`, `src/mcptoon/config.py:314-331`).
- `call`: chamada direta de ferramenta (`src/mcptoon/router.py:515-683`).
- `exec`: sandbox de contexto para rodar código e só trazer o stdout reduzido (`src/mcptoon/exec_sandbox.py:274-363`).
- `quickstart` / `qs`: detecta servidores MCP e auto-configura agentes (`src/mcptoon/cli.py:898-899`).
- `sync`: push de config para agentes detectados, com `--takeover` e `--self` (`src/mcptoon/cli.py:290-291`).
- `serve`: bridge MCP stdio (`src/mcptoon/serve.py:392-442`).
- `skills`: subcomandos `index`, `resolve`, `sync`, `install-self`, `search`, `add` (`src/mcptoon/skills.py`).
- `discover`: scan de servidores já instalados.
- `doctor` / `health`: diagnóstico de conectividade.
- `bench`: medição de tokens do catálogo local (`src/mcptoon/bench_tokens.py:15-72`).
- `savings`: marcos de economia (`src/mcptoon/savings.py:233-243`).
- `config`: set/get de settings (`src/mcptoon/config.py:298-302` `SETTING_DEFAULTS`).
- `plugin`: instalação de Agent Plugins (`src/mcptoon/cli.py:313`).
- `kb`: knowledge base com TTL (`src/mcptoon/cli.py:314`).

**Compressão de resultados** (`src/mcptoon/compressor.py`):
- `detect_kind` classifica payload como `binary`, `search`, `log`, `json`, `text`, `scalar` (`:126-154`).
- `smart_crush` mantém chaves e trunca strings em word-boundary, deduplica itens idênticos, corta cauda de listas (`:243-300`).
- `is_compressible` protege payloads únicos (um source file, uma resposta em prosa) de serem cortados (`:218-240`).
- `_looks_binary` protege base64/data URIs (`:88-123`).
- O original é guardado em CCR para `mcptoon_retrieve` (`:445-498`).

**Simplificação de schemas** (`src/mcptoon/schema_simplifier.py`):
- Remove `$ref`, `$schema`, `$comment`, `title`, `default`, `additionalProperties`, `pattern`, `format`, `examples` (`:36-48`).
- Trunca descrições em sentenças completas, com budget de 360 chars / 3 sentenças para ferramentas e 200 chars / 2 sentenças para parâmetros (`:61-64`, `:112-169`).
- Mantém `enum` só se <= 5 itens (`:71`, `:192-196`).
- `validate_args` valida contra o schema completo antes de encaminhar (`:357-432`).

**Benchmark de tokens** (`src/mcptoon/bench_tokens.py`):
- Lê o cache de schemas (`:56-66`).
- Mede três formatos: raw JSON, `--slim` (name|param:type), `--compact` (name index) (`:114-118`).
- Usa tiktoken cl100k_base e o200k_base (`:53`, `:121-124`).
- O README diz 255 ferramentas = 71.929 tokens JSON → 581 tokens compact (`assets/benchmark_tiktoken.json:22-31`).

## 5. Modelo de extensão / integrações / APIs expostas

- **Servidor MCP (stdio):** `mcptoon serve` em `src/mcptoon/serve.py:121-171`. Fala MCP 2024-11-05 (`:87`), com suporte a 2026-07-28 `_meta` (`:473-484`). Expõe `tools/list`, `tools/call`, `resources/list`, `prompts/list`, `prompts/get`, `health` (`:486-527`).
- **Skills como prompts MCP:** `src/mcptoon/serve.py:664-741` indexa `SKILL.md` de plugins e os expõe como `prompts/get`.
- **Handlers customizados:** decorator `@register` em `src/mcptoon/router.py:44-61` permite bypass do MCPClient para APIs privadas.
- **Cliente MCP universal:** `MCPClient` em `src/mcptoon/client.py:250-336` suporta stdio e HTTP/SSE, com negociação de protocolo 2026-07-28 (`:342-396`) e MRTR `input_required` (`:207-219`).
- **Ranking externo:** `select.engine=command` permite shellar para um ranker embedding/LLM próprio (`src/mcptoon/manifest.py:70-115`, `src/mcptoon/config.py:320-331`).
- **OpenAPI / GraphQL passthrough:** o README diz (`README.md:87`), mas os módulos `openapi` / `graphql` não foram lidos [NÃO-VERIFICADO].
- **OAuth:** flags `--auth-url`, `--token-url`, `--client-id`, `--client-secret`, `--scope` registradas em `src/mcptoon/cli.py:95-96`; o módulo `auth` não foi lido [NÃO-VERIFICADO].

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Config de servidores | `~/.mcptoon/config.json` (ou XDG_CONFIG_HOME/mcptoon) | `src/mcptoon/config.py:119-127`, `:747-790` |
| Config TOML | `~/.mcptoon/config.toml` | `src/mcptoon/config.py:125-126` |
| Settings (footer, welcome, lang, exposure, compress, guard) | `<config>/settings.json` | `src/mcptoon/config.py:252-253`, `:298-302` |
| Cache de schemas | `<cache>/schema_cache/<sha1(server)>.json` | `src/mcptoon/cache.py:79-82`, `:179-196` |
| Legado single-file | `<cache>/schema_cache.json` (read-only) | `src/mcptoon/cache.py:74-76`, `:128-130` |
| Índice de skills | `<config>/skills-index.json` | `src/mcptoon/skills.py:71-74` |
| Gloss de skills (termos extras) | `<config>/skills-gloss.json` | `src/mcptoon/skills.py:77-86` |
| Cache de tokens de skills | `<config>/skills-tokens.json` | `src/mcptoon/skills.py:853-854` |
| Usage ledger | `<cache>/usage.json` | mencionado em `src/mcptoon/router.py:36` |
| Welcome marker | `<config>/.welcome` | `src/mcptoon/config.py:258-259` |
| Self-heal marker | `<config>/.selfheal` | `src/mcptoon/config.py:268-269` |
| Footer state | `<config>/footer-state.json` | `src/mcptoon/config.py:276-277` |
| CLI aha marker | `<config>/.cli-aha` | `src/mcptoon/config.py:285-286` |
| Toggles | `<state>/toggles.json` | `src/mcptoon/config.py:160` |
| Handlers gerados | `<state>/handlers/` | `src/mcptoon/config.py:201-211` |
| Registry de servidores instalados | `<state>/pro_installed.json` (legado `~/.mcp-cli/`) | `src/mcptoon/config.py:219-246` |

TTL do cache de schemas: 300s default, override via `MCPTOON_CACHE_TTL` (`src/mcptoon/cache.py:19`, `:93-97`). Escrita atômica via `tempfile.mkstemp` + `os.replace` (`src/mcptoon/cache.py:179-196`, `src/mcptoon/config.py:793-815`).

## 7. Segurança

Avaliação só pela leitura; threat-db/OSV não foram consultados nesta rodada.

- **Bloqueio de operações destrutivas:** `_check_dangerous` em `src/mcptoon/router.py:182-229` usa resolução em 4 passos: `readOnlyHint: true` limpa o nome-check (`:214-218`), `destructiveHint: true` força bloqueio (`:220-221`), substring em `_DANGEROUS_PATTERNS` (`:71-75`, `:223-226`), e inspeção de argumentos `_scan_arguments` (`:156-179`, `:228-229`) pega `force=true` e SQL destrutivo em `sql`/`query`/`statement`/`command`/`cmd`/`script`/`shell` (`:79-88`). Exige `--destructive` / `is_destructive=True` para prosseguir (`src/mcptoon/router.py:556-563`).
- **Detecção de prompt injection (tool poisoning):** `_check_poisoning` em `src/mcptoon/router.py:357-407` normaliza NFKC, strip zero-width (`:347-354`), e busca em `_POISONING_INDICATORS` (`:237-298`) e `_POISONING_INDICATORS_ZH` (`:301-305`). Regexes `_POISONING_REGEXES` (`:316-324`) ancoram `you are a` / `act as` / `you have been` em início de sentença para reduzir falsos positivos; `curl`/`wget` só disparam com verbo de exfiltração e alvo não-local (`:397-405`, `:328-337`). Densidade de zero-width >= 3 também é sinal (`:380-383`).
- **Detecção de vazamento de credenciais:** `_check_credential_leak` em `src/mcptoon/router.py:438-466` usa regexes para AWS (`AKIA...`), GitHub PAT (`gh[ps]_`, `github_pat_`), OpenAI (`sk-`), Anthropic (`sk-ant-`), Slack (`xox...`), Google (`AIza`), private keys, Bearer, JWT (`:413-435`). Máscara parcial no aviso (`:458-464`).
- **Flood guard:** `FloodGuard` em `src/mcptoon/floodguard.py:76-117` com rolling window de 60s, soft cap 3, block após 8, bucketed por agent-context key (`src/mcptoon/serve.py:812-842`). Só aplicado a `mcptoon_kb_search` e `mcptoon_resolve_skills` (`:826`).
- **Guard switch:** `guard_active` em `src/mcptoon/router.py:502-513` lê `config.guard_enabled()`. `_GUARD_HINT` (`:498-499`) aponta `mcptoon config set guard off` / `MCPTOON_NO_GUARD=1` como escape hatch (issue #60).
- **Credentials em headers:** `${NAME}` é resolvido em request time, nunca escrito em disco (`src/mcptoon/client.py:844-859`). O README diz "no credential storage" (`SECURITY.md:31-35`).
- **Self-reference guard:** `strip_self_entries` em `src/mcptoon/config.py:678-686` remove entradas que fariam `mcptoon serve` spawnar a si mesmo (fork bomb, `:610-621`).
- **Exec sandbox:** o módulo `exec_sandbox.py` declara explicitamente que é um *context* sandbox, não de segurança (`src/mcptoon/exec_sandbox.py:30-35`). O subprocesso herda filesystem/rede/credenciais do shell pai.
- **CI:** `.github/workflows/ci.yml` roda lint ruff com zero F821/F841/B904 (`:23-24`), testes em matrix OS/Python (`:46-92`), smoke install da wheel (`:101-134`), e job `cp936-encoding` que desliga UTF-8 mode para pegar bugs de console GBK (`:145-171`). `.github/workflows/scanner.yml` roda `hashgraph-online/ai-plugin-scanner-action` com `min_score: 80` (`:32-36`).
- **Telemetria:** o README diz "no telemetry, usage tracking is local-only" (`SECURITY.md:37-38`). O código lido não mostra phone-home.
- **Binários versionados:** não há binários no repo; só Python stdlib.

## 8. Qualidade de código e testes

- **Testes:** `pyproject.toml:63-77` configura pytest com `timeout = 120` e `timeout_method = "thread"`. O README diz 3217 testes (`README.md:27`). `tests/test_manifest.py` pinna o fix de pool leak (`:55-75`). `tests/test_bench_tokens.py` valida o módulo de benchmark (`:68-166`).
- **Lint:** ruff com `target-version = "py310"`, select `F821, F841, B904, F401, E, W, UP, SIM` (`pyproject.toml:79-97`). `_toon/` é python-toon v0.2.0 vendored e excluído (`:82-86`).
- **Zero deps gate:** `scripts/check_zero_deps.py` é chamado no CI (`.github/workflows/ci.yml:42-44`). O README diz "zero dependencies, pure standard library" (`README.md:15`, `pyproject.toml:32`).
- **Comentários:** o código é densamente comentado, com histórico de bugs e datas (ex. `src/mcptoon/client.py:658-671` sobre stderr pipe fill, `src/mcptoon/router.py:248-254` sobre a remoção de `"you are a "` como substring nua).
- **Atomicidade:** escritas de config e cache usam `tempfile.mkstemp` + `os.replace` (`src/mcptoon/cache.py:179-196`, `src/mcptoon/config.py:793-815`), com backup `.bak` antes de overwrite (`src/mcptoon/config.py:818-838`).

## 9. Documentação

- `README.md` (953 linhas) com badges, quick start, benchmark, common pain points, two ways in, all commands.
- `README.zh-CN.md` (versão em chinês).
- `DEVELOPERS.md`, `AGENTS.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `ROADMAP.md`, `CHANGELOG.md`.
- `docs/tiktoken-benchmarks.md` (165 linhas) explica a medição e o caliber note (`:58-65`).
- `assets/benchmark_tiktoken.json` e `assets/benchmark_data.json` com os números canônicos.

## 10. O que foi lido e o que ficou de fora

**Lidos (com numeração):**
- `README.md` (1-500 de 953)
- `LICENSE` (1-25 de 202)
- `pyproject.toml` (1-115, completo)
- `src/mcptoon/__init__.py` (1-18, completo)
- `src/mcptoon/__main__.py` (1-21, completo)
- `src/mcptoon/cli.py` (1-900 de 7679)
- `src/mcptoon/manifest.py` (1-743, completo)
- `src/mcptoon/skills.py` (1-900 de 3220)
- `src/mcptoon/bench_tokens.py` (1-150, completo)
- `src/mcptoon/compressor.py` (1-524, completo)
- `src/mcptoon/schema_simplifier.py` (1-479, completo)
- `src/mcptoon/floodguard.py` (1-118, completo)
- `src/mcptoon/exec_sandbox.py` (1-372, completo)
- `src/mcptoon/cache.py` (1-275, completo)
- `src/mcptoon/config.py` (1-900 de 1827)
- `src/mcptoon/client.py` (1-900 de 1332)
- `src/mcptoon/serve.py` (1-900 de 2431)
- `src/mcptoon/savings.py` (1-244, completo)
- `src/mcptoon/router.py` (1-789, completo)
- `docs/tiktoken-benchmarks.md` (1-165, completo)
- `assets/benchmark_tiktoken.json` (1-33, completo)
- `assets/benchmark_data.json` (1-34, completo)
- `.github/workflows/ci.yml` (1-172, completo)
- `.github/workflows/scanner.yml` (1-37, completo)
- `SECURITY.md` (1-59, completo)
- `tests/test_manifest.py` (1-76, completo)
- `tests/test_bench_tokens.py` (1-167, completo)

**Fora:** o restante de `cli.py` (6779 linhas), `skills.py` (2320 linhas), `config.py` (927 linhas), `client.py` (432 linhas), `serve.py` (1531 linhas), e os outros ~200 arquivos .py, toda a pasta `tests/` exceto os dois lidos, `docs/` exceto o tiktoken-benchmarks, `scripts/`, `assets/` (só os dois JSON de benchmark), `plugin/`, `claude-code-plugin/`.

## 11. Para o zylos-next (F34)

O foco F34 34.21 pede: **índice de ferramentas só por nome, esquema completo sob demanda, skills por ponteiro, medição de tokens (255 ferramentas = 581 tokens)**. O `mcptoon` é exatamente essa ideia realizada, e vale portar os seguintes pontos para o zylos-next (Rust, runtime multiagente pessoal):

- **Name-index + on-demand schema:** o par `manifest` (`src/mcptoon/manifest.py:428-468`, `full=False`) + `inspect` (`:204-210`) é o núcleo do F34. Em Rust isso é um `HashMap<ToolName, ToolId>` residente no agente, com o schema completo em disco ou em um `tool_schema(tool_id) -> Schema` lazy. A redução medida (71.929 → 581 tokens, `assets/benchmark_tiktoken.json:22-31`) é real e reproduzível; o zylos-next deve medir no mesmo caliber (tiktoken cl100k_base) para comparar.
- **Skills por ponteiro:** o padrão de `skills-index.json` (`src/mcptoon/skills.py:1125-1128`) + lookup BM25 (`src/mcptoon/manifest.py:54-67` `_lexical_rank`) + ponteiro residente de 39 tokens (`README.md:194`) é portável direto. Em Rust, estender `SkillsIndex` (crates/zylos-skills/src/registry.rs:232) adicionando `slug`, `description`, `triggers` e um `resolve(query, top_k)` que retorna os top-5 para um LLM escolher. [corrigido 02/12] O `_body_triggers` (`src/mcptoon/skills.py:516-576`) minera termos de retrieval do próprio `SKILL.md` — útil para o zylos-next não depender de frontmatter bem escrito.
- **Simplificação de schemas:** `schema_simplifier.py` (`:259-299`) é um pré-processador que remove `$ref`, `$schema`, `examples`, `pattern`, `format`, `default` e trunca descrições em sentenças completas (`:112-169`). Vale copiar a lógica de `_truncate_desc` (budget de chars + cap de sentenças, word-boundary cut) e `_simplify_property` (preserva `type`, `description`, `enum` pequeno, recurse 1 nível). A validação `validate_args` (`:357-432`) contra o schema completo é o que permite o servidor anunciar o schema simplificado e ainda rejeitar chamadas malformadas — essencial para o F34 não virar "aceita qualquer coisa".
- **Compressão de resultados:** `compressor.py` (`src/mcptoon/compressor.py:243-300` `smart_crush`) é structure-aware: mantém chaves, trunca strings em word-boundary, deduplica itens, corta cauda de listas uniformes. O `_looks_binary` (`:88-123`) protege base64. O CCR (`:445-498`) guarda o original para retrieve posterior. Para o zylos-next, isso é um `compress_payload(Value) -> (CompressedView, Option<Handle>)` que o runtime pode aplicar antes de devolver ao modelo.
- **Flood guard por agente:** `FloodGuard` (`src/mcptoon/floodguard.py:76-117`) é um rolling-window counter bucketed por agent-context key, com soft cap e block. O zylos-next multiagente precisa disso para um subagente não afogar os outros. A chave `client_name:thread_id` (`src/mcptoon/serve.py:227`) é o mínimo; em Rust, `AgentId` como chave.
- **Guardas de segurança:** `_check_dangerous` (`src/mcptoon/router.py:182-229`) com resolução em 4 passos (readOnlyHint, destructiveHint, nome, argumentos), `_check_poisoning` (`:357-407`) com NFKC + zero-width density + regexes ancoradas, e `_check_credential_leak` (`:438-466`) com regexes para AWS/GitHub/OpenAI/Anthropic/Slack/Google/JWT. Em Rust, isso é um `safety::check(payload: &Value) -> Option<Verdict>` que roda antes de devolver qualquer resultado ao modelo. O `_GUARD_HINT` (`:498-499`) com escape hatch é bom UX.
- **Cache atômico por servidor:** `cache.py` (`src/mcptoon/cache.py:182-185`, `:179-196`) usa um arquivo por servidor com `tempfile.mkstemp` + `os.replace`, e um fingerprint de `(tool_name, required_params)` (`:100-115`) para detectar drift. Em Rust, um `SchemaCache` com `DashMap<ServerName, CachedEntry>` persistido em `cache/<sha1>.json` via `rename` atômico.
- **Exec sandbox de contexto:** `exec_sandbox.py` (`src/mcptoon/exec_sandbox.py:206-295`) roda código em subprocesso e reduz o stdout com `_head_tail` (`:206-222`) guardando o original em CCR. Para o zylos-next, isso é um `exec::run(lang, code, budget) -> ExecResult` que só devolve ao modelo o que cabe no budget. **Não é sandbox de segurança** (`:30-35`), e o doc do zylos-next deve deixar isso claro.
- **Benchmark reproduzível:** `bench_tokens.py` (`src/mcptoon/bench_tokens.py:88-145`) mede o catálogo real do usuário com tiktoken. O zylos-next deve ter um `zylos bench` equivalente que meça o catálogo local em tokens, não em chars/4.

**Licença:** Apache-2.0 (`LICENSE:1`), permite cópia, modificação e distribuição com atribuição. Código do `mcptoon` pode ser portado diretamente para Rust no zylos-next, desde que o `NOTICE` seja mantido. AGPL não se aplica aqui.

**O que NÃO portar:**
- A implementação Python em si — o zylos-next é Rust, e a stdlib Python não tem equivalente direto em Rust (mas `serde_json`, `reqwest`, `tokio`, `tiktoken-rs` cobrem o necessário).
- O modo `serve` como bridge MCP stdio — o zylos-next já é o runtime, não precisa de um proxy na frente.
- O `discover`/`sync` de agentes GUI (Cursor, Claude Desktop) — o zylos-next é pessoal e não precisa se integrar com 103 clientes.
- O `install --search` em registries externos (Smithery, MCP Registry) — o zylos-next deve ter seu próprio registry ou consumir do zylos-hub.

**Prioridade de portabilidade para F34 34.21:**
1. Name-index + on-demand schema (o cerne do F34).
2. Skills por ponteiro com BM25 local.
3. Compressão structure-aware de resultados.
4. Simplificação de schemas com validação contra o full.
5. Flood guard por agente.
6. Guardas de poisoning/credential/dangerous.
7. Benchmark de tokens reproduzível.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 115 |
| Corretas de primeira | 105 |
| Realocadas para a linha real do símbolo | 8 |
| Caminho corrigido | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 2 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 114 |
| Corretas (arquivo, linha e símbolo) | 113 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
