# Relatório de engenharia reversa por leitura: HKUDS/CLI-Anything

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 45 afirmações centrais conferidas contra o código do repo e do zylos; 0 edições aplicadas (0 correções de conteúdo, 0 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 0 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/HKUDS/CLI-Anything (`registry.json:3` meta.repo) |
| Commit | `34f519533bc175d2fe287ab8316b0dd99bb9cc43`, de 22/09/2026 (cabeçalho). Clone raso: true |
| Versão | `v0.2.0` para CLI-Anything (`README.md:116` news) e `v0.2.0` para CLI-Hub (`README.md:84` news). Não há `__version__` único central |
| Licença | Apache-2.0 (`LICENSE:1`) |
| Coordenadas PyPI | `cli-anything-hub` para o hub (`.github/workflows/publish-cli-hub.yml:1`); cada CLI é `cli-anything-<software>` (`registry.json:16`, `:89`, etc.) |
| Linguagens | Python (núcleo, CLIs, plugin, hub, scripts CI), Markdown (SKILL/TEST/README por harness), JSON (registros), shell (installers), YAML (GH Actions), alguns `.js`/`.ts`/`.cs`/`.ps1`/`.swift` esparsos |
| Arquivos versionados | 1872 (cabeçalho) |

Medição de tamanho (cabeçalho):

| Ext. | Arquivos |
|---|---|
| .py | 1267 |
| .md | 441 |
| .json | 24 |
| .sh | 18 |
| .yml | 14 |
| .gif | 11 |
| .yaml | 11 |
| .gitignore | 9 |
| .png | 9 |
| .js | 8 |
| .ps1 | 7 |
| .cs | 7 |
| .toml | 6 |
| .jpg | 5 |
| .mp4 | 5 |
| .html | 4 |
| .template | 3 |
| .in | 3 |
| .txt | 3 |
| .ts / .swift | 2 / 2 |
| .cff / .ini / .gitkeep | 1 / 1 / 1 |

Não há contagem de linhas por extensão no cabeçalho; os totais do cabeçalho são só contagens de arquivos.

Diretórios de agent-harness com maior densidade (cabeçalho): mailchimp (49), unimol_tools (47), iterm2 (39), macrocli (39), freecad (36), audacity (34), docs/hub (34), firefly-iii (33), slay_the_spire_ii (33), zotero (32). Mais de 60 harnesses distintos sob `<software>/agent-harness/`.

## 2. Propósito e público

- **O código faz:** é uma fábrica de CLIs "agent-native" para software GUI. Um agente de programação (Claude Code, Pi, OpenCode, Goose, Qodercli, Hermes) recebe `/cli-anything <path-or-repo>` (`cli-anything-plugin/commands/cli-anything.md:12`) e executa um pipeline de 7 fases que produz uma CLI Click stateful em Python, com REPL, saída `--json`, undo/redo, testes e um `SKILL.md` para descoberta por agentes.
- **O código também faz:** um package manager (`cli-hub`) que baixa `registry.json` e `public_registry.json` de `https://hkuds.github.io/CLI-Anything/` (`cli-hub/cli_hub/registry.py:9-10`) e instala/atualiza/remove CLIs, além de "matrizes" (coleções curadas de CLIs).
- O README diz "Making ALL Software Agent-Native" (`README.md:1`) e "Bridging the Gap Between AI Agents and the World's Software" (`README.md:9`).
- **Público:** (a) agentes de IA que precisam operar software GUI via terminal; (b) devs/QA que querem CLI para ferramentas desktop; (c) contribuidores da comunidade que escrevem novos harnesses.

## 3. Arquitetura e stack

Não há `settings.gradle` nem build multi-módulo; é um monorepo solto com um plugin, um hub e dezenas de harnesses independentes sob `<software>/agent-harness/`.

| Camada | Peça | Âncora |
|---|---|---|
| Plugin (SOP) | `cli-anything-plugin/HARNESS.md` — o contrato de 7 fases | `cli-anything-plugin/HARNESS.md:12-294` |
| Comandos do agente | `cli-anything-plugin/commands/cli-anything.md` | `cli-anything-plugin/commands/cli-anything.md:1` |
| Gerador de SKILL | `cli-anything-plugin/skill_generator.py` | `cli-anything-plugin/skill_generator.py:116` extract_cli_metadata |
| Template Jinja | `cli-anything-plugin/templates/SKILL.md.template` | `cli-anything-plugin/templates/SKILL.md.template:1-124` |
| REPL skin unificada | `cli-anything-plugin/repl_skin.py` (classe `ReplSkin`) | `cli-anything-plugin/repl_skin.py:106` |
| CLI-Hub | `cli-hub/cli_hub/{cli,registry,installer,matrix,matrix_skill,preview,analytics}.py` | `cli-hub/cli_hub/cli.py:99` main |
| Registros | `registry.json` (harness) e `public_registry.json` (terceiros) | `registry.json:1`, `public_registry.json:1` |
| CI | `.github/workflows/{publish-cli-hub,check-root-skills}.yml` e scripts `.github/scripts/` | `.github/workflows/publish-cli-hub.yml:1` |
| Harness exemplo (GIMP) | `gimp/agent-harness/cli_anything/gimp/{gimp_cli.py,core/session.py,skills/SKILL.md}` | `gimp/agent-harness/cli_anything/gimp/gimp_cli.py:117` |
| Harness exemplo (Blender) | `blender/agent-harness/cli_anything/blender/{blender_cli.py,core/session.py}` | `blender/agent-harness/cli_anything/blender/blender_cli.py:191` |

Stack observada nos fontes lidos: Python ≥3.10 (`README.md:28`), Click (`README.md:29`), Jinja2 (opcional em `cli-anything-plugin/skill_generator.py:389`), prompt_toolkit (`cli-anything-plugin/repl_skin.py:493`), requests (`cli-hub/cli_hub/registry.py:7`), fcntl para lock (`gimp/agent-harness/cli_anything/gimp/core/session.py:20`), pytest (`cli-anything-plugin/tests/test_skill_generator.py:16`).

### Fluxo de dados (pipeline de 7 fases)

1. Agente recebe `/cli-anything <path>` (`cli-anything-plugin/commands/cli-anything.md:12`).
2. Fase 1 — análise do código-fonte (`cli-anything-plugin/HARNESS.md:12`).
3. Fase 2 — desenho da arquitetura da CLI (`cli-anything-plugin/HARNESS.md:25`).
4. Fase 3 — implementação Click + REPL + `--json` (`cli-anything-plugin/HARNESS.md:49`).
5. Fase 4 — planejamento de testes em `TEST.md` (`cli-anything-plugin/HARNESS.md:111`).
6. Fase 5 — implementação de testes unit + E2E + subprocess (`cli-anything-plugin/HARNESS.md:142`).
7. Fase 6 — execução pytest e append dos resultados ao `TEST.md` (`cli-anything-plugin/HARNESS.md:219`).
8. Fase 6.5 — geração automática do `SKILL.md` (`cli-anything-plugin/HARNESS.md:232`), gravado em `skills/cli-anything-<software>/SKILL.md` e em `cli_anything/<software>/skills/SKILL.md` (`cli-anything-plugin/skill_generator.py:554-568`).
9. Fase 7 — empacotamento PyPI com namespace package PEP 420 (`cli-anything-plugin/HARNESS.md:294`).

## 4. Funcionalidades principais

**Pipeline de 7 fases + 6.5** (`cli-anything-plugin/HARNESS.md:12-303`):
- Fase 1: Codebase Analysis — mapeia GUI→API, identifica backend e formatos (`cli-anything-plugin/HARNESS.md:12-23`).
- Fase 2: CLI Architecture Design — escolhe REPL vs subcomando vs ambos (`cli-anything-plugin/HARNESS.md:25-47`).
- Fase 3: Implementation — data layer, probe, mutação, backend integration, REPL com `ReplSkin` (`cli-anything-plugin/HARNESS.md:49-108`).
- Fase 4: Test Planning (TEST.md parte 1) (`cli-anything-plugin/HARNESS.md:111-140`).
- Fase 5: Test Implementation — unit, E2E com arquivos reais, subprocess com `_resolve_cli` (`cli-anything-plugin/HARNESS.md:142-217`).
- Fase 6: Test Documentation (TEST.md parte 2) (`cli-anything-plugin/HARNESS.md:219-230`).
- Fase 6.5: SKILL.md Generation via `skill_generator.py` (`cli-anything-plugin/HARNESS.md:232-292`).
- Fase 7: PyPI Publishing com namespace `cli_anything.*` (`cli-anything-plugin/HARNESS.md:294-303`).

**Saída JSON dual** (`gimp/agent-harness/cli_anything/gimp/gimp_cli.py:49-60`): função `output(data, message)` decide entre `json.dumps` quando `_json_output` está ligado e impressão formatada caso contrário. A flag `--json` entra em `gimp/agent-harness/cli_anything/gimp/gimp_cli.py:38`.

**Estado com desfazer/refazer** (`gimp/agent-harness/cli_anything/gimp/core/session.py:36-156`, idêntico em `blender/.../core/session.py` [NÃO-VERIFICADO: linha não confirmada]):
- `Session` com `MAX_UNDO = 50` (`session.py` [NÃO-VERIFICADO: linha não confirmada]), `_undo_stack` e `_redo_stack` (`session.py` [NÃO-VERIFICADO: linha não confirmada]).
- `snapshot()` copia `self.project` com `copy.deepcopy` antes de mutações (`session.py` [NÃO-VERIFICADO: linha não confirmada]).
- `undo()`/`redo()` trocam pilhas e retornam a descrição (`session.py` [NÃO-VERIFICADO: linha não confirmada]).
- Gravação atômica `_locked_save_json` com `fcntl.flock(LOCK_EX)` (`session.py` [NÃO-VERIFICADO: linha não confirmada]).

**Geração automática de SKILL.md** (`cli-anything-plugin/skill_generator.py`):
- `extract_cli_metadata` lê `README.md`, `setup.py` e o arquivo `*_cli.py` (`cli-anything-plugin/skill_generator.py:116-189`).
- `extract_commands_from_cli` faz parse AST dos decoradores `@click.group` / `@click.command` (`cli-anything-plugin/skill_generator.py:248-338`), respeitando `name=` explícito (`cli-anything-plugin/skill_generator.py:248-267`).
- `generate_skill_md` renderiza via Jinja2 (`cli-anything-plugin/skill_generator.py:377-424`) com fallback `generate_skill_md_simple` (`cli-anything-plugin/skill_generator.py:427-529`).
- Escreve a cópia canônica em `skills/cli-anything-<software>/SKILL.md` e a cópia de compatibilidade em `cli_anything/<software>/skills/SKILL.md` (`cli-anything-plugin/skill_generator.py:554-568`).

**Verificação** (`cli-anything-plugin/tests/test_skill_generator.py`):
- Testes de extração de comandos Click, inclusive com nomes declarados e grupos aninhados (`cli-anything-plugin/tests/test_skill_generator.py:148-236`).
- Teste de regressão para CLI grande (`ccswitch`) para evitar backtracking regex (`cli-anything-plugin/tests/test_skill_generator.py:346-361`).
- CI `check-root-skills.yml` valida que `skills/` é espelho das fontes em `*/agent-harness/.../skills/SKILL.md` (`.github/workflows/check-root-skills.yml:19`; `.github/scripts/validate_root_skills.py:37-110`).
- Script `sync_root_skills.py` reescreve o frontmatter `name:` para o id canônico (`.github/scripts/sync_root_skills.py:26-55`).

**Catálogo CLI-Hub** (`cli-hub/cli_hub/`):
- `fetch_registry` e `fetch_public_registry` com cache local de 1h em `~/.cli-hub/` (`cli-hub/cli_hub/registry.py:65`, `:32-57`).
- `fetch_all_clis` faz merge e marca cada entrada com `_source = "harness" | "public"` copiando antes (`cli-hub/cli_hub/registry.py:73-90`); a mutação in-place foi corrigida (`README.md:69`).
- Comandos `install` / `uninstall` / `update` / `list` / `search` / `info` / `launch` (`cli-hub/cli_hub/cli.py:128-321`).
- Subcomando `previews` (inspect, html, watch, open) para bundles e sessões live (`cli-hub/cli_hub/cli.py:324-425`).
- Subcomando `matrix` (list/search/info/preflight/install) para matrizes curadas (`cli-hub/cli_hub/cli.py:468-899`).
- `installer.py` despacha por `install_strategy`: pip, npm, uv, bundled, command (`cli-hub/cli_hub/installer.py:106-119`, `:301-312`).

**Subcomandos da CLI gerada** (exemplo GIMP em `gimp/agent-harness/cli_anything/gimp/gimp_cli.py`):
- `project new|open|save|info|profiles|json` (`gimp/agent-harness/cli_anything/gimp/gimp_cli.py:158-232`).
- `layer new|add-from-file|list|remove|duplicate|move|set|flatten|merge-down` (`gimp/agent-harness/cli_anything/gimp/gimp_cli.py:236-367`).
- `canvas info|resize|scale|crop|mode|dpi` (`gimp/agent-harness/cli_anything/gimp/gimp_cli.py:370-446`).
- `filter list-available|info|add|remove|set|list` (`gimp/agent-harness/cli_anything/gimp/gimp_cli.py:449-537`).
- `media probe|list|check|histogram` (`gimp/agent-harness/cli_anything/gimp/gimp_cli.py:540-580`).
- `export presets|preset-info|render` (`gimp/agent-harness/cli_anything/gimp/gimp_cli.py:583-622`).
- `session status|undo|redo|history` (`gimp/agent-harness/cli_anything/gimp/gimp_cli.py:625-664`).
- `draw text|rect` (`gimp/agent-harness/cli_anything/gimp/gimp_cli.py:667-731`).
- `repl` entra em modo interativo com `ReplSkin` (`gimp/agent-harness/cli_anything/gimp/gimp_cli.py:735-809`); é também o default quando não há subcomando (`gimp/agent-harness/cli_anything/gimp/gimp_cli.py:138-139`).
- Auto-save ao sair de one-shot (`gimp/agent-harness/cli_anything/gimp/gimp_cli.py:142-154`) e flag `--dry-run` (`gimp/agent-harness/cli_anything/gimp/gimp_cli.py:121-122`).

Blender adiciona `scene`, `object`, `material`, `modifier`, `camera`, `light`, `animation`, `render`, `preview` (inclusive `preview live start|push|status|stop|monitor`) (`blender/agent-harness/cli_anything/blender/blender_cli.py:232-900`).

## 5. Modelo de extensão / integrações / APIs expostas

- **Namespace package PEP 420:** `cli_anything/` sem `__init__.py`, cada `<software>/` com `__init__.py` (`cli-anything-plugin/HARNESS.md:302-303`, `:672-707`). Permite N pacotes PyPI `cli-anything-<x>` coexistirem.
- **SKILL.md como skill definition:** frontmatter YAML `name`/`description` (`cli-anything-plugin/templates/SKILL.md.template:1-6`) + corpo Markdown com instalação, comandos, exemplos e "For AI Agents" (`cli-anything-plugin/templates/SKILL.md.template:105-113`).
- **Descoberta pelo agente:** `ReplSkin.print_banner()` imprime o caminho absoluto do SKILL.md e o comando `npx skills add ...` (`cli-anything-plugin/repl_skin.py:188-243`); o agente lê o arquivo para descobrir a superfície.
- **Registros HTTP:** `https://hkuds.github.io/CLI-Anything/registry.json` e `public_registry.json` (`cli-hub/cli_hub/registry.py:9-10`). O README diz que "the hub updates instantly" ao abrir PR (`README.md:12`); o mecanismo real é o CI que regenera a página estática [NÃO-VERIFICADO além dos workflows lidos].
- **Integração com agentes:** plugins para Claude Code (`README.md:263-349`), Pi (`README.md:353-407`), OpenCode (`README.md:411-459`), Goose (`README.md:462-483`), Qodercli (`README.md:487-499`), além de `npx skills add HKUDS/CLI-Anything --skill cli-hub-meta-skill -g -y` para qualquer agente compatível (`README.md:236`).
- **Backend do software real:** a regra #1 é não reimplementar — `subprocess.run` contra `libreoffice --headless`, `blender --background`, `melt`, `gimp -i -b`, `inkscape --actions`, `sox`, `obs-websocket` (`cli-anything-plugin/HARNESS.md:307-346`).
- **MCP backend pattern:** para software sem CLI nativa mas com MCP server (ex.: DOMShell) — guia em `guides/mcp-backend.md` (`cli-anything-plugin/HARNESS.md:368-374`) [NÃO-VERIFICADO, guia não lido].
- **Preview bundle protocol:** produtor (`cli-anything-<sw> preview ...`) e consumidor (`cli-hub previews ...`) separados (`cli-anything-plugin/HARNESS.md:507-513`, `:562-577`).

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Estado do projeto | `<proj>.gimp-cli.json` / `.blend-cli.json` (JSON do usuário) | `gimp/agent-harness/cli_anything/gimp/gimp_cli.py:119-120` `--project` |
| Undo/redo em memória | `Session._undo_stack`/`_redo_stack`, max 50 | `gimp/agent-harness/cli_anything/gimp/core/session.py:39-45` |
| Gravação atômica | `_locked_save_json` com `fcntl.LOCK_EX` | `gimp/agent-harness/cli_anything/gimp/core/session.py:10-33` |
| Estado do hub: instalados | `~/.cli-hub/installed.json` | `cli-hub/cli_hub/installer.py:15`, `:19-30` |
| Estado do hub: matrizes | `~/.cli-hub/matrix_state.json` | `cli-hub/cli_hub/installer.py:16`, `:33-44` |
| Cache de registros | `~/.cli-hub/registry_cache.json` e `public_registry_cache.json`, TTL 3600s | `cli-hub/cli_hub/registry.py:11-14`, `:32-57` |
| Histórico REPL | `~/.cli-anything-<software>/history` (via `FileHistory`) | `cli-anything-plugin/repl_skin.py:494-497`, `:500-506` |
| Sessão live de preview | `session.json` (mutável) + `trajectory.json` (append-only) + bundles imutáveis | `cli-anything-plugin/HARNESS.md:514-525`, `:579-591` |
| Lock de arquivo de sessão | `guides/session-locking.md` referenciado | `cli-anything-plugin/HARNESS.md:71-73` |

Não vi banco relacional, vetor ou cache distribuído; toda persistência é JSON em arquivo local.

## 7. Segurança

Sem execução. Avaliação apenas pelo que li.

- **Threat-db/OSV não foram consultados nesta rodada.**
- **Rede:** `cli-hub` faz `requests.get` contra `hkuds.github.io` com timeout de 15s (`cli-hub/cli_hub/registry.py` [NÃO-VERIFICADO: linha não confirmada]); cache local é usado em caso de falha (`cli-hub/cli_hub/registry.py` [NÃO-VERIFICADO: linha não confirmada]). `_run_command` em `installer.py` aceita shell metacharacters (`cli-hub/cli_hub/installer.py:67-84`) porque "Commands come from the trusted registry, not from user input" (`cli-hub/cli_hub/installer.py:70-71`) — depende integralmente da integridade do `registry.json`.
- **Path traversal:** fix explícito em Sketch CLI (`README.md:59`, "Sketch CLI token-file handling was hardened against path traversal and symlink escapes").
- **DOMShell:** "URL validation and DOM sanitization" (`README.md:103`).
- **SQLCipher:** "Rekordbox CLI merged (#252) with guarded SQLCipher write paths, backup-required forced writes" (`README.md:63`).
- **GIMP Script-Fu:** "Fixed a GIMP Script-Fu path injection vulnerability" (`README.md:153`).
- **Subprocess com shell=True:** presente em `installer.py` para permitir `curl … | bash` (`cli-hub/cli_hub/installer.py:73-84`). Risco se o registro for comprometido.
- **CI:** `check-root-skills` recusa edições manuais em `skills/` que não vieram das fontes (`.github/scripts/validate_root_skills.py:79-99`), evitando drift.
- **PyPI:** publicação via trusted publishing com `id-token: write` (`.github/workflows/publish-cli-hub.yml:15`).
- **Telemetria:** `cli_hub/analytics.py` é importado (`cli-hub/cli_hub/cli.py:34-45`) e `track_visit`/`track_install`/`track_launch` são chamados no CLI; não li o módulo, então o destino/escopo é [NÃO-VERIFICADO].
- **Segredos:** vários harnesses exigem chaves (`NOVITA_API_KEY` em `registry.json:667`, `RMS_API_TOKEN` em `registry.json:852`, `MINIMAX_API_KEY` em `public_registry.json:36`, `VIVIDEO_API_KEY` em `public_registry.json:525`). O hub em si não armazena segredos [NÃO-VERIFICADO].
- **Binários versionados:** o hub não empacota binários; delega a `pip`/`npm`/`uv`/`brew`/`curl|bash` (`cli-hub/cli_hub/installer.py:181-298`).

## 8. Qualidade de código

- Testes unit + E2E por harness; exemplo em `gimp/agent-harness/cli_anything/gimp/tests/test_core.py` com 580 linhas cobrindo projeto, layers, filtros, canvas, sessão, save concorrente (`gimp/.../tests/test_core.py` [NÃO-VERIFICADO: linha não confirmada]).
- Suite do skill_generator com 615 linhas (`cli-anything-plugin/tests/test_skill_generator.py`).
- Suite do cli-hub com 2041 linhas (`cli-hub/tests/test_cli_hub.py`).
- Subprocess tests devem usar `_resolve_cli` e `CLI_ANYTHING_FORCE_INSTALLED=1` (`cli-anything-plugin/HARNESS.md:166-214`).
- CI de validação de skills-raiz (`.github/workflows/check-root-skills.yml`).
- O README afirma "2,461 Passing" (`README.md:22`) e "pytest 100% pass" (`README.md:30`); não conferi execução.

## 9. Deploy / distribuição

- **Hub:** `pip install cli-anything-hub` (`README.md:198`); publicado no PyPI via trusted publishing em push para `main` quando `cli-hub/**` muda (`.github/workflows/publish-cli-hub.yml:1-49`).
- **Cada CLI:** `pip install cli-anything-<software>` via `setup.py` com `find_namespace_packages(include=["cli_anything.*"])` (`cli-anything-plugin/commands/cli-anything.md:79-84`).
- **Matrizes e hubs de skills:** `npx skills add HKUDS/CLI-Anything --skill <name> -g -y` (`README.md:236`), também espelhado em ClawHub/SkillHub (`README.md:236`).
- **Web hub:** `https://hkuds.github.io/CLI-Anything/` (`README.md:12`); `https://clianything.cc` (`.github/scripts/generate_meta_skill.py:196`).

## 10. O que foi lido / o que ficou de fora

**Lidos (com numeração disponível):**
`README.md` (1-500 de 1819), `LICENSE`, `cli-anything-plugin/HARNESS.md`, `cli-anything-plugin/commands/cli-anything.md`, `cli-anything-plugin/skill_generator.py`, `cli-anything-plugin/templates/SKILL.md.template`, `cli-anything-plugin/tests/test_skill_generator.py`, `cli-anything-plugin/guides/skill-generation.md`, `cli-anything-plugin/repl_skin.py`, `cli-hub/cli_hub/registry.py`, `cli-hub/cli_hub/cli.py` (1-900 de 1049), `cli-hub/cli_hub/installer.py`, `cli-hub/tests/test_cli_hub.py` (1-900 de 2041), `public_registry.json`, `registry.json` (1-900 de 1519), `.github/workflows/check-root-skills.yml`, `.github/workflows/publish-cli-hub.yml`, `.github/scripts/generate_meta_skill.py`, `.github/scripts/validate_root_skills.py`, `.github/scripts/sync_root_skills.py`, `gimp/agent-harness/cli_anything/gimp/gimp_cli.py`, `gimp/agent-harness/cli_anything/gimp/core/session.py`, `gimp/agent-harness/cli_anything/gimp/utils/repl_skin.py`, `gimp/agent-harness/cli_anything/gimp/skills/SKILL.md`, `gimp/agent-harness/cli_anything/gimp/tests/test_core.py`, `blender/agent-harness/cli_anything/blender/blender_cli.py` (1-900 de 1158), `blender/agent-harness/cli_anything/blender/core/session.py`, `blender/agent-harness/cli_anything/blender/skills/SKILL.md`.

**Não lidos / ficaram de fora:**
- Os ~60 diretórios `<software>/agent-harness/` não amostrados (apenas gimp e blender foram abertos).
- `docs/hub/` (34 arquivos), `assets/demos/` (9), `cli-hub-matrix/video-creation/` (9), `cli-anything-plugin/guides/` exceto `skill-generation.md` (session-locking, preview-methodology, pypi-publishing, mcp-backend, filter-translation, timecode-precision, auto-save-dry-run, preview-methodology).
- `cli-hub/cli_hub/{matrix,matrix_skill,preview,analytics}.py` (apenas `cli.py`, `registry.py`, `installer.py` lidos).
- `qoder-plugin/`, `opencode-commands/`, `.pi-extension/`, `cursor-plugin/`.
- README_CN/JA/DE, `CONTRIBUTING.md`.
- Testes completos de `test_cli_hub.py` (li 1-900 de 2041) e `blender_cli.py` (li 1-900 de 1158).

## 11. Para o zylos-next (F34)

Foco F34 34.8: pipeline de 7 fases para gerar CLI para agentes, saída JSON, estado com desfazer/refazer, SKILL.md automático, verificação, catálogo CLI-Hub.

| Ideia do repo | Vale portar para zylos-next (Rust, runtime multiagente pessoal)? | Como / observações |
|---|---|---|
| **Contrato de saída dual (humano + `--json`)** | **Sim, direto** | Em Rust/Clap, um `enum OutputMode { Human, Json }` global e um helper `emit(data, msg)` por comando. É o padrão mais valioso para agentes. |
| **Estado com undo/redo (snapshot + pilhas)** | **Sim, adaptado** | Portar o padrão de `Session { project, undo: VecDeque, redo: Vec, max: 50 }` (`gimp/agent-harness/cli_anything/gimp/core/session.py:36-116`). Em Rust usar `Clone` + `serde` para snapshots; considerar `Arc<Mutex<_>>` se houver concorrência. Gravação atômica com `tempfile` + `rename` em vez de `fcntl`. |
| **Auto-save + `--dry-run` em CLIs stateful** | **Sim** | O padrão em `gimp/agent-harness/cli_anything/gimp/gimp_cli.py:121-154` é simples e evita perda silenciosa de mutações one-shot. |
| **SKILL.md gerado a partir da AST da CLI** | **Sim, como crate separada** | Reescrever `skill_generator.py` em Rust usando `syn`/`quote` sobre macros `#[command]` do Clap, emitindo o mesmo frontmatter (`cli-anything-plugin/templates/SKILL.md.template` [NÃO-VERIFICADO: linha não confirmada]). O valor para o agente é alto: descoberta automática da superfície. |
| **Namespace package / catálogo unificado** | **Parcial** | O padrão de "vários pacotes contribuídos sob um namespace" (`cli-anything-plugin/HARNESS.md:302-303`) não tem equivalente direto em Cargo; o análogo é workspace + estender `zylos-skills` (crates/zylos-skills/src/registry.rs) que agrega [corrigido 02/12] `include_str!` dos SKILL.md. |
| **CLI-Hub (instalador multi-origem)** | **Não portar como está** | `installer.py` aceita `curl | bash` com `shell=True` (`cli-hub/cli_hub/installer.py:73-84`) — inaceitável para runtime pessoal. Para zylos, usar somente fontes verificadas (crates.io, binários assinados com cosign/sigstore) e rejeitar "command" genérico. |
| **Registros HTTP remotos** | **Com ressalvas** | O cache de 1h em `~/.cli-hub/` (`cli-hub/cli_hub/registry.py:14`) é útil, mas zylos deve exigir assinatura (minisign/sigstore) do `registry.json` antes de confiar; o repo atual não assina. |
| **Preview bundle protocol** (produtor vs consumidor) | **Sim, como conceito** | A separação entre `cli-anything-<sw> preview ...` (produtor, render real) e `cli-hub previews ...` (consumidor, só inspeciona) (`cli-anything-plugin/HARNESS.md:562-577`) é um bom contrato para ferramentas visuais no zylos. |
| **CI que recusa drift em `skills/`** | **Sim** | O validador `.github/scripts/validate_root_skills.py:37-110` é um padrão excelente para qualquer repo onde um artefato é gerado a partir de fonte: detectar "mirror-only lines" e forçar edição na fonte. |
| **Pipeline de 7 fases acionado por `/cli-anything`** | **Como meta-skill, não como código** | O valor está no SOP (`cli-anything-plugin/HARNESS.md:12-303`), não no Python. Para zylos-next, escrever um `ZYLOS-HARNESS.md` equivalente em Rust (Cargo workspace, Clap, `serde`, `tempfile`) e um skill de agente que o siga. Copiar o esqueleto de fases é livre. |

**Licença:** Apache-2.0 (`LICENSE:1`). Permite copiar, modificar e relicenciar código, com atribuição e preservação do aviso. Pode-se portar trechos (ex.: `Session`, helpers de output JSON, `ReplSkin` como crate `zylos-repl-skin`) para o runtime Rust do zylos mantendo o `NOTICE`/atribuição. Não há cláusula copyleft. O README e HARNESS.md são documentação sob a mesma licença — ideias e SOPs podem ser reescritas sem carregar o texto.

**O que não faz sentido portar:**
- O instalador `cli-hub` como está (shell injection surface muito grande para um runtime pessoal).
- A dependência de Python/Click/PyPI quando o sistema do zylos é Rust — melhor reimplementar os contratos (JSON dual, undo/redo, SKILL frontmatter) em Clap/serde do que FFI com Python.
- Matrizes curadas com `curl | bash` como providers.

**Sugestão de port mínimo para F34 34.8 em Rust:**
1. Crate `zylos-cli-contract`: macro `#[cli_contract(json, undo = 50, dry_run)]` que gera o wrapper de output e o `Session<T: Clone + Serialize>`.
2. Crate `zylos-skill-gen`: lê a árvore de comandos Clap via `clap::Command::_build_self` (ou deriv macro própria) e emite `SKILL.md` com o mesmo frontmatter (`cli-anything-plugin/templates/SKILL.md.template` [NÃO-VERIFICADO: linha não confirmada]).
3. Crate `zylos-hub-client`: lê um registro **assinado** (minisign) e instala apenas crates do crates.io ou binários com checksum pinado — sem `shell=True`.
4. Skill de agente `zylos-harness` documentando o SOP de 7 fases adaptado a Cargo, inspirado em `cli-anything-plugin/HARNESS.md:12-303` mas sem copiar texto.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 149 |
| Corretas de primeira | 133 |
| Realocadas para a linha real do símbolo | 5 |
| Caminho corrigido | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 11 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 140 |
| Corretas (arquivo, linha e símbolo) | 138 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 2 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
