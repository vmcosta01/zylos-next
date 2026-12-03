# agency-agents — descrição factual (engenharia reversa por leitura de fonte)

Raiz do clone (somente leitura), daqui em diante `<R>`:
`C:\Users\<usuario>\AppData\Local\Temp\claude\47e879206b499f3c\56bef4a6-839e-4b4f-b263-f6670fb1e8f7\scratchpad\repos\msitarzewski__agency-agents`

Nenhum código do repositório foi executado. Toda contagem abaixo veio de `find`/`grep`/`git` rodados sobre `<R>` em 2026-11-29.

## 1. Identificação

| campo | valor | âncora |
|---|---|---|
| Repo | github.com/msitarzewski/agency-agents | `<R>/README.md` (badges) |
| Commit | `8ae6164602c95ca78828b148b9052460ee426885` (2026-11-08, autor Michael Sitarzewski) | `git log -1` |
| Licença | MIT, "Copyright (c) 2025 AgentLand Contributors" | `<R>/LICENSE` |
| Arquivos | 384 rastreados fora de `.git`: 330 `.md`, 31 `.sh`, 9 `.yml`, 4 `.py`, 4 `.json`, 1 `.ps1`, 1 `.sha256`, 1 `.example` | `find` |
| Tamanho | cerca de 5,7 MB sem `.git` | `du` |
| Linguagens | conteúdo em Markdown (prompts); ferramentas em Bash (cerca de 5,6k linhas em `scripts/*.sh`, sendo `install.sh` 1801 e `convert.sh` 954) e Python 3 (4 scripts: `build-hermes-plugin.py` 610, `check-hermes-config-rewrite.py` 380, `check-hermes-plugin.py`, `test-hermes-plugin.py`); um PowerShell | `wc -l <R>/scripts/*` |
| Agentes | **283** arquivos `.md` com frontmatter em 18 divisões. A contagem bate com as 283 linhas `agent` de `<R>/scripts/convert-outputs.sha256`. O README fala em "230+ agents" (`<R>/README.md:1152`), número desatualizado em relação ao disco | `find`/`grep` |
| Histórico | o clone é **raso** (`git rev-parse --is-shallow-repository` = true, 1 commit visível). Por isso nº de commits, contribuintes e data do primeiro commit ficam **[NÃO-VERIFICADO]** | `git` |

Agentes por divisão (arquivos `.md` que começam com `---`): engineering 66, specialized 59, marketing 37, game-development 21, gis 13, security 12, design 10, sales 9, testing 9, paid-media 7, project-management 7, academic 6, product 6, spatial-computing 6, support 6, finance 5, healthcare 3, research 1.

## 2. Propósito e público

- É uma coleção de "personalidades" de agentes de IA, isto é, system prompts especializados por função (frontend, backend, marketing, vendas, saúde, GIS etc.). Uso pretendido: instalar como subagentes/regras/skills em ferramentas de código agêntico (`<R>/README.md` linhas 1-30, seção "What Is This?").
- O público são usuários dessas ferramentas: Claude Code, Codex, Gemini CLI, Copilot, Cursor, opencode, Qwen, Aider, Windsurf, Kimi, OpenClaw, Hermes, Mistral Vibe, ZCode, DeepSeek Harness e Osaurus. A lista sai de `<R>/tools.json`.
- O README divulga um app desktop separado ("Agency Agents", repo `msitarzewski/agency-agents-app`) que instala o catálogo (`<R>/README.md:9-17`). O app **não está neste repo**. Comportamento do app: [NÃO-VERIFICADO].
- Há traduções mantidas por terceiros em outros repos, zh-CN e pt-BR (`<R>/README.md:1130-1132`). Não foram analisadas.

## 3. Arquitetura e stack

O repo é **conteúdo mais pipeline de conversão e instalação**. Não há runtime, servidor nem biblioteca.

Camadas:
1. **Fonte canônica dos agentes**: `<R>/<divisão>/*.md`, com frontmatter YAML e corpo Markdown.
2. **Catálogos JSON** que servem de fonte única de verdade:
   - `<R>/divisions.json`: divisão, label, ícone Lucide e cor. O `_note` desse arquivo diz que `integrations/`, `strategy/`, `examples/` e `scripts/` não são divisões.
   - `<R>/tools.json`: contrato de instalação por ferramenta. Campos: `id`, `detect.dirs`, `dest.{user,project}` com template `{slug}`, `format` (renderer), `installKind` (`per-agent`, `roster` ou `plugin`), `scope`, `slugFrom`, `slugPrefix`, `version`.
   - `<R>/strategy/runbooks.json`: rosters de slugs por cenário, consumidos pelo app conforme o `_note`.
3. **Conversão**: `<R>/scripts/convert.sh` renderiza cada agente para cada `format` (por exemplo `codex-toml`, `cursor-mdc`, `gemini-md`, `qwen-md`, `skill-md`, `kimi-agent`, `openclaw-workspace`, `vibe-toml`, `aider-conventions`, `windsurf-rules`) e grava em `<R>/integrations/<tool>/`. As saídas geradas são ignoradas pelo git (`<R>/.gitignore`, bloco "Generated integration files"). Só os `README.md` de `integrations/*` são versionados.
4. **Instalação**: `<R>/scripts/install.sh` copia ou cria symlinks dos arquivos convertidos para os diretórios da ferramenta. A seleção é feita por `--tool`, `--division`, `--agent` ou `--agents-file`. Há também `--dry-run`, `--parallel`, wizard interativo e overrides por variável de ambiente (`CLAUDE_CONFIG_DIR`, `CODEX_AGENTS_DIR`, `HERMES_HOME` etc.). Fonte: cabeçalho de `install.sh`, linhas 1-60.
5. **Biblioteca comum**: `<R>/scripts/lib.sh`, carregada por `convert.sh` e `install.sh` ("Single source of truth so convert + install always agree", linha 55).
6. **Plugin Hermes**: `<R>/scripts/build-hermes-plugin.py` gera um plugin "lazy-router" (`agency-agents-router`). O roster fica num JSON em disco e o plugin expõe só 4 ferramentas (seção 5).

Fluxo de dados: `<divisão>/*.md` → `convert.sh` (por `format` de `tools.json`) → `integrations/<tool>/…` → `install.sh` → `~/.claude/agents/`, `~/.codex/agents/*.toml`, `.cursor/rules/*.mdc`, `CONVENTIONS.md`, `~/.hermes/plugins/…` etc. Os destinos vêm de `tools.json`, campo `dest`.

## 4. Funcionalidades principais

- **Formato de agente**: frontmatter com `name`, `description`, `color`, `emoji`, `vibe`. Exemplo: `<R>/engineering/engineering-backend-architect.md:1-7`. `tools:` é opcional e aparece em 17 agentes. `model:` não aparece em nenhum. O corpo segue um esqueleto recorrente: "Your Identity & Memory", "Core Mission", "Critical Rules You Must Follow", "Deliverables" (com templates/código), "Communication Style", "Learning & Memory", "Success Metrics", "Advanced Capabilities". Ver os cabeçalhos nas linhas 9-247 desse arquivo. O lint exige apenas `name`, `description` e `color` (`<R>/scripts/lint-agents.sh:39`). As seções são só recomendadas e geram WARN (linha 5).
- **Orquestrador como prompt**: `<R>/specialized/agents-orchestrator.md` ("Autonomous pipeline manager…"). É texto de prompt e não contém código.
- **Doutrina NEXUS**: `<R>/strategy/nexus-strategy.md` (1110 linhas), com playbooks por fase 0-6 (`<R>/strategy/playbooks/phase-*.md`), runbooks de cenário (`<R>/strategy/runbooks/scenario-*.md`), templates de handoff e prompts de ativação (`<R>/strategy/coordination/`).
- **Exemplos de workflow multiagente**: `<R>/examples/workflow-startup-mvp.md`, `workflow-landing-page.md`, `workflow-book-chapter.md`, `workflow-with-memory.md`, `nexus-spatial-discovery.md`.
- **Conversão para 17 ferramentas**: `<R>/tools.json` e `<R>/scripts/convert.sh`.
- **Instalador com seleção, symlink, dry-run e paralelismo**: `<R>/scripts/install.sh:1-60`.
- **Registro no OpenClaw** pela CLI do OpenClaw (`openclaw agents list --json`, `openclaw agents add … --non-interactive`, em `<R>/scripts/install.sh:1009,1029`).
- **Ativação do plugin Hermes**: reescrita de `~/.hermes/config.yaml` (`plugins.enabled`) via `python3` embutido (`<R>/scripts/install.sh:1236-1241,1481`), com teste dedicado em `<R>/scripts/check-hermes-config-rewrite.py`.
- **Detector de duplicata entre agentes**: `<R>/scripts/check-agent-originality.sh`. Compara shingles de 8 palavras com entidades neutralizadas e falha a partir de 40% de sobreposição (warn a partir de 20%). Roda no CI sobre os arquivos alterados (`<R>/.github/workflows/lint-agents.yml:72-73`).
- **Manifesto de saídas por hash**: `<R>/scripts/convert-outputs.sha256` (v2), com 283 entradas `agent`, 15 `tool` e 3 `contract`. Detecta drift do conversor e é verificado por `<R>/scripts/test-convert-outputs.sh`.
- **Localização zh-CN dos nomes**: `<R>/scripts/i18n/agent-names-zh.json` mais `localize-agents-zh.ps1`, que edita os arquivos já instalados (`<R>/scripts/i18n/README.md`).

## 5. Modelo de extensão, integrações e APIs expostas

- **Adicionar agente**: criar o `.md` com frontmatter numa divisão existente. Ele passa por lint e pela checagem de originalidade (`<R>/CONTRIBUTING.md`, `<R>/.github/ISSUE_TEMPLATE/new-agent-request.yml`, `<R>/.github/PULL_REQUEST_TEMPLATE.md`).
- **Adicionar divisão**: criar o diretório, a entrada em `divisions.json` e os arrays `AGENT_DIRS` em `convert.sh`/`lint-agents.sh`, além do filtro de paths em `lint-agents.yml`. `check-divisions.sh` falha se esses lugares divergirem (`_note` de `<R>/divisions.json`).
- **Adicionar ferramenta**: entrada em `tools.json`, um `convert_<tool>` (ou reuso de um `format`) e um `install_<tool>`. `check-tools.sh` impõe a consistência (`_note` de `<R>/tools.json`).
- **API exposta**: só o plugin Hermes gerado. Ele registra `agency_agents_search`, `agency_agents_inspect`, `agency_agents_load` e `agency_agents_delegate` (`<R>/scripts/build-hermes-plugin.py:253-308,463-485`). `delegate` usa `ctx.subagent_lifecycle.launch(SubagentLaunchRequest(...))` com wait, timeout e cancel, e cai para um prompt de fallback (linhas 375-400). Essa API é do host Hermes. O comportamento em runtime é [NÃO-VERIFICADO], porque o código não foi executado.
- **Integrações documentadas**: um README por ferramenta em `<R>/integrations/<tool>/README.md` (19 `.md` no total, incluindo `mcp-memory`).
- Não há API HTTP, SDK nem pacote publicado neste repo. Distribuição por npm/pip/brew: não encontrada no repo, logo [NÃO-VERIFICADO] fora dele.

## 6. Estado, persistência e memória

- O repositório **não guarda estado de runtime**. Os agentes são arquivos estáticos.
- A "memória" dos agentes é **declarativa**: as seções "Identity & Memory" e "Learning & Memory" do prompt (por exemplo `<R>/engineering/engineering-backend-architect.md:13-17,215`) não têm mecanismo por trás.
- Memória persistente opcional via MCP: `<R>/integrations/mcp-memory/README.md` descreve um servidor MCP genérico com `remember`/`recall`/`rollback`/`search` e um padrão de seção "Memory Integration" para colar no prompt (linhas 32-37). Há um exemplo em `<R>/integrations/mcp-memory/backend-architect-with-memory.md`. `<R>/integrations/mcp-memory/setup.sh` **não instala nada**: só imprime instruções e verifica se existe `~/.config/claude/mcp.json`, `~/.cursor/mcp.json` ou `.mcp.json`. Nenhum servidor concreto é especificado.
- Os handoffs entre agentes são manuais (copiar e colar) ou via memória MCP (`<R>/examples/workflow-with-memory.md:3,28-37`).
- Estado do plugin Hermes: roster em `data/agents.json` dentro do plugin gerado (`<R>/scripts/install.sh:1532`).

## 7. Segurança, isolamento e supply-chain (resultado da lente de repo)

- **O que é executável**: só os scripts de `<R>/scripts/` (Bash, Python, PowerShell) e `<R>/integrations/mcp-memory/setup.sh`. Os 283 agentes são texto. `<R>/SECURITY.md` diz o mesmo e proíbe código executável dentro dos `.md` de agente.
- **Rede**: procurei clientes HTTP de linha de comando, `wget`, `pip `, `npm `, `npx ` e `git clone` em `install.sh`, `convert.sh`, `lib.sh` e `build-hermes-plugin.py`. Resultado: **zero ocorrências executáveis**. As únicas menções a `pip install`/`npm install` são comentários e `echo` em `mcp-memory/setup.sh:21-22,71`. Os imports Python são todos da stdlib, mais `yaml` em `check-hermes-config-rewrite.py:42,64`. Não há `requirements.txt`, `package.json` nem lockfile de dependências.
- **Operações destrutivas**: há `rm -rf` com escopo restrito, por exemplo `find "$d" -mindepth 1 -maxdepth 1 ! -name README.md -exec rm -rf {} +` (`<R>/scripts/install.sh:454`, `<R>/scripts/convert.sh:755`). `rm -rf -- "$dest"` aparece com comentários de guarda contra `../` e diretório de plugins compartilhado (`install.sh:1489-1523`, `convert.sh:748`). Nenhum `sudo`. Nenhum `eval` encontrado no grep.
- **Efeitos fora do diretório**: o instalador escreve em diretórios do usuário (`~/.claude/agents`, `~/.codex/agents`, `~/.gemini/…`, `~/.hermes/plugins` etc., conforme `tools.json`). Ele **modifica a config de terceiros** em `~/.hermes/config.yaml` e registra agentes via CLI `openclaw` (seção 4).
- **Segredos**: o grep por padrões de chave (prefixos `sk-`, `AKIA` e `ghp_`) deu zero. O `.env.example` citado no pedido não existe. O único `.example` é `<R>/scripts/agents-to-install.example`.
- **Prompt injection no conteúdo**: o grep por "ignore previous", "disregard" e por pipe de download para shell achou 2 arquivos, ambos **defensivos**. `<R>/engineering/engineering-prompt-engineer.md:176` lista entradas adversariais para teste. `<R>/project-management/project-management-meeting-notes-specialist.md:29` manda tratar conteúdo colado como dado. Não foi feita leitura integral dos 283 prompts. Ausência de instrução arriscada em todos eles fica [NÃO-VERIFICADO].
- **CI e supply-chain**: 6 workflows em `<R>/.github/workflows/`. Todos usam `actions/checkout@v4`, **pinado por tag, não por SHA**. Nenhum declara `permissions:`, então valem os defaults do GitHub. Nenhum usa `pull_request_target` nem `secrets.`. Os gatilhos são `pull_request` e `push` em `main`. `lint-agents.yml` passa `$CHANGED_FILES`, derivado de nomes de arquivo do PR, para `check-agent-originality.sh` (linha 73), mas sob `pull_request` sem segredos.
- **Integridade**: `convert-outputs.sha256` verifica determinismo das saídas do conversor. Não é assinatura de release.
- **Veredito da lente**: risco de supply-chain **baixo** para quem usa só os `.md`, que são inertes. Para quem roda `install.sh` o risco é **moderado-baixo**: script local sem rede, mas que escreve em configs de várias ferramentas e reescreve `config.yaml` do Hermes. O risco real é de **conteúdo**: prompts de terceiros viram system prompts com eventual `tools:` concedido. O threat-db do Córtex não foi consultado, ver seção 10.

## 8. Observabilidade, testes, CI e maturidade

- **Testes**: cerca de 25 scripts `test-*.sh` e `test-hermes-plugin.py` (unittest) em `<R>/scripts/`. Cobrem frontmatter, colisão de slug, saída por symlink, falha em paralelo, cercas de código, placeholders Qwen, destino Hermes, posse de link, continuação após falha, completude da seleção e registro OpenClaw.
- **CI**:
  - `test-install.yml` roda em ubuntu e macOS (bash 3.2 e 5), com `bash -n` e `test-install.sh`.
  - `check-tools.yml` encadeia cerca de 15 testes de convert/install.
  - `lint-agents.yml` faz lint dos alterados, checagem de originalidade, frontmatter dobrado e placeholders Qwen.
  - `check-divisions.yml`, `check-runbooks.yml` e `check-hermes-config-rewrite.yml` cobrem o resto.
  - Os workflows **não foram executados aqui**. Status verde no upstream: [NÃO-VERIFICADO].
- **Observabilidade**: não se aplica, não há runtime. O instalador tem `--dry-run` e logs bufferizados por ferramenta no modo paralelo (`install.sh` cabeçalho, `test-install-parallel-logs.sh`).
- **Maturidade (sinais observados)**: há referências a issues numeradas acima de 1000 (`<R>/README.md:1007`, issue #1081) e um `FUNDING.yml` (`github: msitarzewski`). Contribuintes e cadência de commits ficam [NÃO-VERIFICADO], porque o clone é raso.

## 9. Limitações e lacunas observadas

- Não há avaliação nem benchmark dos agentes. Os "Success Metrics" de cada prompt são autodeclarados (por exemplo `engineering-backend-architect.md:224`), e não existe dataset de eval no repo (nenhum diretório de eval encontrado).
- O lint exige só 3 campos de frontmatter. A estrutura do corpo é só recomendada, gerando WARN (`lint-agents.sh:5,39`).
- A memória é declarativa, e a integração MCP não fixa nenhum servidor (`integrations/mcp-memory/setup.sh`).
- A orquestração multiagente (NEXUS, orchestrator) é doutrina em texto e não tem executor. A exceção é o `delegate` do plugin Hermes, que depende do host.
- A contagem do README ("230+") está desatualizada frente aos 283 em disco.
- O OpenCode registra cerca de 119 agentes e descarta o resto silenciosamente. É limitação upstream documentada, e o instalador emite aviso (`<R>/README.md:114`).
- Pinagem de actions por tag e ausência de `permissions:` explícitas no CI.
- `strategy/` não tem frontmatter e fica fora do lint de agentes. Cobertura de checagem sobre `strategy/` além de `check-runbooks.sh`: [NÃO-VERIFICADO].
- Domínios sensíveis como `healthcare/` (3 agentes) são só prompts, sem mecanismo de verificação de conteúdo.

## 10. Lentes executadas e skips

| lente | status | justificativa |
|---|---|---|
| REPO_ANALYSIS_PROTOCOL | **executada parcialmente, pelo coordenador, por leitura estática** (find/grep/git/wc sobre `<R>`) | a delegação ao `agente-avaliador-repo` **falhou** com o erro "Concurrent subagent limit reached". Desvio do papel registrado: a análise não foi feita por especialista isolado. `~/.claude/REPO_ANALYSIS_PROTOCOL.md` e o threat-db **não foram consultados**. Leitura feita por amostragem (3 a 5 agentes lidos, os outros cobertos por grep), sem leitura integral dos 283 prompts nem das 1801 linhas de `install.sh` |
| REA (reverse-engineer-anything) | SKIP | não há binário distribuído no repo. O app desktop vive em outro repo e está fora do escopo |
| mimic | SKIP | não há API viva nem tráfego a capturar. A única superfície de API é o plugin Hermes gerado, que exigiria executar código do repo, o que foi vedado |
| Auditoria isolada (juiz≠gerador) | **não executada** | este relatório não passou por auditor independente. Recomenda-se rodar `agente-auditar` sobre ele antes de usá-lo como base do plano |
