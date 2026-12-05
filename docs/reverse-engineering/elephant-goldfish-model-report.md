# elephant-goldfish-model (EGM): relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/google/elephant-goldfish-model` (pedido como `google/elephant-goldfish-model`; `git remote -v` e `plugin.json` (`repository`) confirmam o mesmo endereço, sem redirecionamento) @ `f2211869d31deaff59d2b478b824bf82fd7a6f6a` (commit de 2026-12-01 17:28:30 -0800, "Align the architecture guide with current workflows (#510)").
> Clone lido: `C:/Users/<usuario>/espectro-repos/elephant-goldfish-model` (raso, somente leitura; nenhum código do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/doc e não foi conferida no código ou configuração que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome | "Elephant-Goldfish Model" (EGM); nome de plugin `egm` | `plugin.json` (`name`, `displayName`) |
| Versão | 0.1.1 (raiz e manifesto Claude iguais) | `plugin.json`, `.claude-plugin/plugin.json` |
| Licença | Apache-2.0 | `LICENSE`, `plugin.json` |
| Autoria | `author.name = "Google"` (raiz) / `"Google LLC"` (Claude); cabeçalhos "Copyright 2026 Google LLC" | `plugin.json`, `.claude-plugin/plugin.json`, `pyproject.toml`, `docs/claude.md` |
| Aviso | "This is not an officially supported Google product" em `README.md` (seção License), `site/src/components/Footer.astro` e no `longDescription` de `plugin.json`. Não está no `LICENSE` | `grep` (medido) |
| Natureza | Plugin de prompts: o "runtime" é Markdown (skills, personas, padrões) mais manifestos por hospedeiro. Python só em instalador, empacotamento, CI e testes; site em Astro | `git ls-files` |
| Tamanho | 295 arquivos versionados: 131 `.md`, 32 `.py`, 23 `.astro`, 22 `.svg`, 17 `.yaml`, 15 `.json`, 12 `.yml`, 8 `.mjs`, 4 `.cjs`, 3 `.ts`. Por diretório: site 69, docs 48, skills 43, tests 34, .github 19 | `git ls-files` (medido) |
| Linhas | skills 3690; agents 672; resources 347; docs 7574; site/src 1587; .github 3081 (inclui `review_pr.py` com 1813); todo `.py` 7555 | `git ls-files <dir> \| xargs cat \| wc -l` (medido; exclui imagens/fontes) |
| Histórico | clone raso (1 commit); cadência não medível | `git log` |

## 2. Propósito e público

- Plugin para assistentes de IA: "Develop ideas with context and review documents with fresh eyes" (`README.md`, `plugin.json`). Três papéis: **Elephant** (guarda contexto do projeto e rascunha a especificação), **Goldfish** (revisores sem a conversa anterior, só com o documento e o material referenciado), **You** (decide trade-offs e aprova) (`README.md`, tabela "How it works").
- Descrito como implementação de "Spec-Driven Development" (só doc: `docs/getting_started.md`, linha 5). A justificativa declarada é reduzir alucinação e retrabalho revisando sem acesso a como o artefato foi gerado (só doc: `docs/index.md`, `docs/faq.md`).
- O fluxo embutido de rascunho e revisão mira especificações de software; para outros documentos, `/egm-review-loop` com revisores e padrões escolhidos (`README.md`). Bootstrap e drift são para bases de código (`README.md`).
- Inspiração declarada: ensaio de Dave Rensin (só doc: `README.md`, "Learn more").
- Princípios de contribuição: "Humans Own the Outcomes" e "Artifact-First UX" (`CONTRIBUTING.md`, linhas 38-40).

## 3. Arquitetura e stack

- **Núcleo agnóstico de hospedeiro**:
  - `skills/egm-*/SKILL.md`: 8 skills (bootstrap, brainstorm, draft, drift-report, lite, resolve, review-loop, review), todas com frontmatter `disable-model-invocation: true` (só invocação explícita). Cada uma tem `TEST.md`, `test_scenarios.yaml`, `agents/openai.yaml` e `assets/icon.svg` (`git ls-files skills`, frontmatter lido).
  - `agents/*.md`: 10 personas canônicas: 8 revisores (codebase_details, comprehension, design_critic, implementation_readiness, inventive_catalyst, structural, style, zoom_out) e 2 orquestradores (synthesizer, bootstrap_orchestrator).
  - `resources/execution_instructions.md`: regras compartilhadas (resolução de caminhos da raiz do plugin, delegação Goldfish, restrições de design/revisão, regras só do `egm-draft`). `resources/document_standards/`: 5 padrões (feature-spec, heilmeier, implementation-readiness, re-implementation, zoom-out).
  - As skills leem `agents/` e `resources/` em tempo de execução, por isso instalar só `skills/` quebra o plugin (`docs/harnesses.md`, "Install").
- **Camada de adaptação por hospedeiro** (só manifestos e adaptadores finos, sem cópia do texto das skills, `docs/harnesses.md`): `plugin.json` (canônico, formato "Agent Plugins 1.0.0" sem `$schema`), `.claude-plugin/` (manifesto, marketplace e 10 adaptadores), `.codex-plugin/plugin.json` + `.agents/plugins/marketplace.json`, `.cursor-plugin/` (8 adaptadores + regra `egm.mdc`), `com.github.copilot/agents/` (9 `.agent.md`), `.windsurf/` (regra + 8 workflows), `adapters/opencode/install.py`, `.plugin/plugin.json`, `.gemini/` (config e styleguide).
- **Ferramental**: Python (pytest 9.0.3, pyyaml 6.0.3, ruff 0.17.4 em `[dependency-groups]`, `pyproject.toml`); empacotamento por `scripts/pack_plugin.py` e `scripts/prepare_release.py` (stdlib).
- **Site** `egm.dev`: Astro `^7.4.12`, `@astrojs/starlight ^0.42.10`, `@material/web 2.5.0`, unified/remark, `starlight-llms-txt`; Node `>=22.23.4`; dev: puppeteer-core, TypeScript (`site/package.json`).

## 4. Funcionalidades principais

- **egm-brainstorm**: conversa de requisitos; só depois de autorização explícita do usuário dispara revisões Goldfish em paralelo (via `egm-synthesizer` ou subagentes diretos) e grava `concepts_brief.md` (`skills/egm-brainstorm/SKILL.md`, linhas 24-54 e 157-163).
- **egm-draft**: transforma o brief ou notas em `design_draft.md`, pausando por seção; durante o draft é proibido escrever código de produção na árvore do projeto (scratchpad fora dela), uma pergunta por vez, e contradição detectada bloqueia qualquer escrita no mesmo turno (`resources/execution_instructions.md`, "Drafting-Only Execution Rules"; `README.md`).
- **egm-review**: 5 estágios (5 Initial Zoom Out + Inventive Catalyst em paralelo; 6 Comprehension sem padrão e sem contexto extra, despachado direto; 7 Critic com design/structural/style; 8 Intermediate Zoom Out; 9 Implementation Readiness com readiness/codebase_details/style). Divide o documento em `FeatureRange`/`DetailedRange` procurando o cabeçalho `## Detailed Implementation Plan` ou sinônimos. Modos interativo, ininterrupto (gera `consolidated_review_report.md` com matriz de rastreabilidade), só feature spec e só implementação. Máximo de 1 re-auditoria por estágio (`skills/egm-review/SKILL.md`).
- **egm-resolve**: classifica achados em `PROPOSE FIX`, `CONTEST`, `ESCALATE`, `DECLINE`, grava `goldfish_review_report.md` e aplica edições aprovadas (`skills/egm-review/SKILL.md`, linha 99; `skills/egm-resolve/SKILL.md`).
- **egm-review-loop**: grupo configurado de revisores e padrões para uma tarefa; usado também dentro dos estágios 7 e 9 (`skills/egm-review/SKILL.md`, `README.md`).
- **egm-drift-report**: instrução para o agente listar os documentos de um diretório, achar o código correspondente (inclusive por grep) e relatar divergências; não dispara subagentes (não consta na lista de skills que delegam em `resources/execution_instructions.md`) (`skills/egm-drift-report/SKILL.md`).
- **egm-bootstrap**: cria/atualiza contratos `README.md` (`Interface`, `Invariants`, `Side Effects`) por diretório: "Peanuts" (folhas) e "Hay" (índices dos pais); poda bottom-up, particionamento adaptativo por profundidade, até 5 workers paralelos (`egm-bootstrap-orchestrator`), portão de aprovação acima de 15 subdiretórios, retorno de worker em JSON (`subtree_index`, esquema em `skills/egm-bootstrap/references/worker-return.schema.json`) (`skills/egm-bootstrap/SKILL.md`).
- **egm-lite**: trilha rápida para iterações pequenas, revisões de spec, refatorações e bugs (só doc: `README.md`; o `SKILL.md` de 434 linhas não foi lido por inteiro).

## 5. Modelo de extensão, integrações e APIs expostas

- Não há API de rede nem servidor: o produto é conteúdo carregado pelo hospedeiro. `docs/privacy.md` declara que o runtime não opera serviço, banco, analytics nem telemetria e não declara servidor MCP (só doc); `scripts/pack_plugin.py` recusa empacotar dependências MCP/app (linha 87) e links simbólicos (linha 72).
- **Delegação por hospedeiro** (`docs/harnesses.md`, tabela "Delegation"): Antigravity `invoke_subagent`; Claude Code ferramenta Agent (aninhamento até 3 níveis por padrão); Codex/ChatGPT ferramentas nativas de spawn detectadas em tempo de execução, sem personas nomeadas (subagente genérico lê o arquivo da persona); omp `task`; Muse subagentes nativos (spawn nomeado rejeitado na 1.4.14). Sem aninhamento, despacho direto em vez do synthesizer; sem ferramenta de subagente, as skills de revisão param (`resources/execution_instructions.md`).
- **Hospedeiros listados**: ChatGPT desktop e Codex desktop (listagem só desktop), Antigravity CLI/App/for IDEs (IDE standalone não suportado por não expor `invoke_subagent`), Claude Code, Claude Cowork, Codex CLI, importação em workspace ChatGPT, omp, Muse (`docs/harnesses.md`, "Install"); experimentais: GitHub Copilot CLI (`docs/copilot.md`), Cursor (`docs/cursor.md`), OpenCode (`docs/opencode.md`), Windsurf/Devin (`docs/harnesses.md`, linha 169). Total: 11 famílias de hospedeiro nomeadas.
- **Copilot**: perfil de entrada `tools: [read, search, edit, agent]`; revisores `tools: [read, search]` (`com.github.copilot/agents/egm.agent.md`, `egm-design.agent.md`).
- **Extensão**: nova skill = diretório em `skills/` com `SKILL.md`, `test_scenarios.yaml` e `TEST.md` (`CONTRIBUTING.md`, linhas 155-156); nova persona = arquivo em `agents/` + adaptador em `.claude-plugin/agents/` listado em `.claude-plugin/plugin.json` (`docs/harnesses.md`, linhas 82-85). Um hospedeiro conta como suportado quando brainstorm, draft e review rodam de ponta a ponta pela instalação do plugin (`docs/harnesses.md`, linhas 177-187).
- Codex: `plugin.json` declara `extensions.com.openai.requires_local_executor: true` e metadados de listagem (`plugin.json`).

## 6. Estado, persistência e memória

- Estado = arquivos no workspace: `concepts_brief.md`, `design_draft.md`, relatórios por estágio (`zoom_out_report.md`, `comprehension_report.md`, `critic_report.md`, `intermediate_zoom_out_report.md`, `implementation_readiness_report.md`, `consolidated_review_report.md`, `goldfish_review_report.md`) (`skills/egm-review/SKILL.md`, `README.md`).
- Regra obrigatória "Artifact-First Delivery": propostas, rascunhos e relatórios não vão para o chat; são gravados em arquivo e só o caminho é compartilhado (`resources/execution_instructions.md`, linhas 53-58; `CONTRIBUTING.md`, linha 40).
- Diretório de artefatos configurável pela linha `EGM artifact directory: <path>` no prompt ou em `CLAUDE.md`/`AGENTS.md`; caminho vindo de arquivo de instruções que resolve fora do workspace (após seguir symlinks) exige confirmação, que não é salva; em headless sem confirmação, cai no diretório de trabalho; caminho dado no prompt não exige confirmação (`docs/harnesses.md`, "Artifact Directory"). O adaptador do synthesizer repete a regra (`.claude-plugin/agents/synthesizer.md`).
- O scratchpad por sessão do hospedeiro não é o diretório de artefatos (só doc: `docs/claude.md`, linha 30).
- Memória: nos adaptadores Claude "no persistent `memory` is configured" (`docs/claude.md`, linha 140). No Codex, contexto novo **não** isola serviços de memória configurados; a regra é não buscar histórico nem memória para suprir contexto (`docs/codex.md`, linhas 69-71).

## 7. Segurança, isolamento e permissões

- **Isolamento Goldfish**: subagente novo por revisão, prompt verbatim, sem transcrição do pai nem raciocínio privado (`resources/execution_instructions.md`; `docs/codex.md`, linhas 52-56, com `fork_context: false` / `fork_turns: "none"`).
- **Claude Code** (conferido nos adaptadores): 8 revisores com `tools: [Read, Grep, Glob]`, `model: inherit`, `omitClaudeMd: true` (`.claude-plugin/agents/*.md`); synthesizer `tools: [Agent, Read, Grep, Glob, Write]` e instrução de escrever só o relatório pedido (`.claude-plugin/agents/synthesizer.md`); bootstrap orchestrator `tools: [Agent, Bash, Read, Grep, Glob, Write, Edit]`, com o aviso explícito de que Bash não é sandbox de arquivo nem de rede (`.claude-plugin/agents/bootstrap_orchestrator.md`). `omitClaudeMd` exige Claude Code 2.1.271+ (só doc: `docs/claude.md`, linha 8). Revisores não abrem URLs; o review salva páginas como arquivo local antes de passar (`docs/claude.md`, linha 158; `skills/egm-review/SKILL.md`, Step 1.3).
- **OpenCode** (conferido no instalador): revisores com `"*": "deny"`, `read` liberado exceto `*.env`/`*.env.*` (com `*.env.example` liberado) e `mcp:*` negado, `glob` liberado, `grep` negado porque não respeita as regras de leitura, `external_directory` só para o bundle; o instalador recusa destino cujo caminho contenha `.env.` (`adapters/opencode/install.py`, linhas 41-44 e 70-78). O agente de entrada tem `read` com `*.env` em `ask`, `grep` liberado e `skill`/`task` restritos a `egm-*` (linhas 92-95).
- **Cursor**: adaptadores declaram `readonly: true` e `permissionMode: readonly`; o loader do CLI lê `permissionMode` (`.cursor-plugin/agents/design_critic.md`; `docs/cursor.md`, linhas 27-30).
- **Limites declarados**: contexto novo não é sandbox de sistema de arquivos; issue #237 relata Codex CLI 0.166.0 entregando `AGENTS.md` de projeto/usuário apesar de `fork_turns: "none"` e Antigravity CLI injetando `AGENTS.md`/`GEMINI.md`; nenhum controle de exclusão de instruções está verificado para Codex ou Antigravity (só doc: `docs/harnesses.md`, linhas 113-117 e 151-159).
- **Supply-chain / CI**:
  - Release: `.github/workflows/release.yml` com `id-token: write` e `attestations: write`, `actions/attest` fixado por SHA, bundle `egm-<tag>.intoto.jsonl`, `SHA256SUMS` conferido com `sha256sum -c` e `gh release create --draft`.
  - ZIP reprodutível: arquivos ordenados e data fixa `(1980, 1, 1, 0, 0, 0)` (`scripts/pack_plugin.py`, linhas 119-125).
  - Bot de triagem de PR: `.github/workflows/pr-triage-review.yml` usa `pull_request_target` (com justificativa `zizmor: ignore`), `permissions: {}` no topo, job `review` só leitura com `GEMINI_API_KEY` e job `post` separado com `pull-requests: write`/`issues: write`. O script `.github/scripts/review_pr.py` (stdlib) chama `generativelanguage.googleapis.com/v1beta` com cadeia de modelos de fallback (`DEFAULT_MODEL = "gemini-4-argon"`, linha 44) e gera `review-plan.json`.
  - Também: `scorecard.yml`, `dependabot.yml`, `CODEOWNERS` (existência conferida por `git ls-files`; conteúdo `[NÃO-VERIFICADO]`).
- **Contribuição**: proibido PR autônomo sem revisão humana; CLA Google exigido; relatório diário de CLA não assinado (lembrete após 7 dias, candidato a fechamento após 14) (`AGENTS.md`, linhas 13-17; `AI_POLICY.md`; `CONTRIBUTING.md`, linhas 161-177).

## 8. Observabilidade, testes, CI e maturidade

- **Unitários** (`pyproject.toml`: `testpaths = ["tests/unit"]`): 21 arquivos em `tests/unit/` (medido) cobrindo frontmatter, links, tabelas Markdown, limite de carga das skills, empacotamento (448 linhas), releases, adaptadores Copilot/Cursor/OpenCode/Windsurf, verificadores de trace Claude/Codex/OpenCode, workflow de CI e o bot de triagem (`test_pr_triage_review.py`, 1133 linhas).
- **Integração opt-in**: ex. `tests/integration/test_claude.py` só roda com `EGM_CLAUDE_LIVE=1` (linhas 15-18); há sondas para Codex, Copilot, Cursor (`cursor_child_reads.py`) e OpenCode (`opencode_native_probe.py`, `opencode_trace_verifier.py`).
- **Verificação por trace**: a regra é que um resumo de conclusão escrito pelo pai não é evidência; conferir os resultados reais das ferramentas do filho (`docs/codex.md`, linhas 58-61). No Cursor, o roteiro consulta o SQLite do filho por chamadas `ReadFile` bem-sucedidas, após snapshot pela API de backup (só doc: `docs/cursor.md`, linhas 173-181).
- **CI** (`.github/workflows/`): `tests.yml` (site: `npm ci`, `npm test`, `astro check`, build, `check:docs`, teste de navegador sem analytics; Python: `ruff check .`, pytest), `copilot-native.yml`, `cursor-native.yml`, `opencode-native.yml`, `deploy-site.yml`, `release.yml`, `pr-triage-review.yml`, `pr-scope-advisory.yml`, `scorecard.yml`, `unsigned-cla-report.yml`.
- **Telemetria**: o pacote de runtime não tem (só doc: `docs/privacy.md`); o site tem `gtag` em `site/src/components/Analytics.astro` e um teste de build sem analytics em `tests.yml`.
- **Maturidade**: versão 0.1.1; pré-1.0 com quebras permitidas em versão minor (só doc: `docs/releases.md`). Antigravity CLI, Claude Code e Codex passam fixtures automatizadas; Cowork e ChatGPT Work com lacunas de trace na nuvem (#105, #106); omp verificado pela comunidade sem fixtures automatizadas; Copilot, Cursor, OpenCode e Windsurf experimentais (só doc: `docs/harnesses.md`, linhas 147-169).

## 9. Limitações e lacunas observadas

- Revisão Goldfish depende de o hospedeiro criar contexto novo; sem isso, as skills param (`README.md`, linha 121; `resources/execution_instructions.md`).
- Vazamento de arquivos de instrução do hospedeiro (Codex 0.166.0, Antigravity) relatado e não mitigado por controle verificado (só doc: `docs/harnesses.md`).
- Contexto novo não isola sistema de arquivos nem memória configurada (só doc: `docs/codex.md`, linhas 69-71).
- Muse: tool projections não suportadas, então as allowlists Claude não restringem revisores no Muse; regressão com HTTP 400 "Recursive JSON schemas are not currently supported" em 1.4.15, e o mesmo erro num filho trivial em 1.4.15 e 1.4.24 (só doc: `docs/harnesses.md`, linha 167; `docs/muse.md`, linhas 75-79).
- omp: `skill://` não lê fora da pasta da skill, então os recursos da raiz exigem caminho absoluto (#455) (só doc: `docs/harnesses.md`, linha 165).
- Inconsistência de contagem: `docs/harnesses.md` fala em "all seven skills" para omp/Muse, mas há 8 diretórios `skills/egm-*` no commit (medido); provável que o texto seja anterior a uma skill [NÃO-VERIFICADO].
- O comportamento das skills é instrução em linguagem natural; a obediência depende do modelo hospedeiro. As restrições aplicadas pelo hospedeiro são só os campos de ferramentas/permissões dos adaptadores (§7).
- Celular/remoto: não há app móvel nem superfície remota própria (nenhum `.swift`/`.kt`/Android em `git ls-files`); o acesso "nuvem" é o do próprio hospedeiro (Cowork, ChatGPT Work).
- Não lidos por inteiro: `skills/egm-lite/SKILL.md`, `skills/egm-draft/SKILL.md`, os 20 documentos de `docs/designs/`, `TESTING.md` e o corpo de `.github/scripts/review_pr.py` além da superfície de API.

## 10. Lentes executadas e skips

- **Lente executada**: só a de repositório (leitura estática do clone com Read/Grep/`git ls-files`/`wc`/`sed`/`head`). Nada do alvo foi executado (nem testes, nem site, nem instalador). Lentes REA (binário/runtime) e mimic (tráfego) não se aplicam: não há binário, o produto é Markdown carregado pelo hospedeiro, e rodar exigiria um hospedeiro autenticado.
- **Delegação**: leitura feita pelo coordenador, sem subagentes (o brief exigiu).
- **Ponto de partida**: rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/elephant-goldfish-model.md` (zylos-next), não conferido. Das ~55 afirmações dele, **14 foram corrigidas ou removidas**, e a lacuna `[NÃO CONSTA NO RESUMO]` (celular) foi resolvida. Exemplos:
  1. "Aviso 'not an officially supported Google product' no `LICENSE`": o aviso não está no `LICENSE`; está em `README.md`, `Footer.astro` e `plugin.json`.
  2. Memória: o rascunho dizia que os revisores operam "sem acesso a serviços de memória configurados pelo hospedeiro". `docs/codex.md` diz o oposto: contexto novo **não** isola memória configurada; há só a instrução de não usá-la.
  3. "Verificação forense... para provar matematicamente": é inspeção de trace/SQLite para conferir leituras do filho; "provar matematicamente" foi removido.
  4. "Detecção Automatizada de Drift... escanear diretórios": `egm-drift-report` é instrução ao agente, sem scanner nem subagentes; reescrito.
  5. Bootstrap como "sumarização recursiva": na verdade são contratos README Interface/Invariants/Side Effects (Peanuts/Hay), até 5 workers, portão >15 subdiretórios e retorno JSON com esquema.
  6. "Mais de 8 ecossistemas (Claude, Codex, ... Muse)": a lista omitia Antigravity; são 11 famílias nomeadas em `docs/harnesses.md`.
  7. Fontes falsas "Resumo do Repositório" (commit, 295 arquivos, linguagens, Windsurf, CI, estrutura) foram trocadas por `git log`/`git ls-files` (medido) e arquivos reais; as linguagens foram recontadas (Astro, com 23 arquivos, estava ausente; TypeScript são só 3 `.ts`).
  8. A seção "10. Multiagente, celular/remoto" do rascunho não segue o modelo: o conteúdo foi redistribuído (§5, §9) e a seção 10 passou a ser a de lentes.
- **Acrescentado** (o rascunho não tinha): bot de triagem de PR que chama a API Gemini via `pull_request_target` com jobs separados de leitura e escrita; regras do instalador OpenCode lidas no código (não só doc); ZIP reprodutível com data fixa; `disable-model-invocation` em todas as skills; os 5 estágios do review com nomes de relatórios; versão 0.1.1; analytics `gtag` no site; inconsistência "seven skills" × 8.

## Funcionalidades marcantes

- **Revisão em 5 estágios com divisão semântica do documento**: cada estágio usa personas e padrões próprios; a compreensão roda sem padrão e sem contexto para testar se o documento se explica sozinho (`skills/egm-review/SKILL.md`, tabela "Stage Specifications").
- **Um conjunto de skills para 11 famílias de hospedeiro sem fork de texto**: adaptadores finos apontam para `agents/` e `resources/` canônicos e só definem ferramentas e isolamento (`docs/harnesses.md`, `.claude-plugin/agents/*.md`, `.cursor-plugin/agents/*.md`, `com.github.copilot/agents/*.agent.md`).
- **Fechamento de permissão por hospedeiro contra bypass**: no OpenCode, `grep` é negado porque contorna as regras de `.env` aplicadas ao `read`, e `mcp:*` é negado (`adapters/opencode/install.py`, linhas 70-78).
- **Regra "resumo do pai não é evidência"**: os testes de integração conferem as leituras reais do subagente filho em transcrições e traces (`docs/codex.md`, linhas 58-61; `tests/integration/opencode_trace_verifier.py`, `tests/integration/cursor_child_reads.py`).
- **Bootstrap de contratos README em enxame limitado**: Peanuts/Hay, particionamento adaptativo, até 5 workers e portão de aprovação humana acima de 15 subdiretórios (`skills/egm-bootstrap/SKILL.md`, `skills/egm-bootstrap/references/worker-return.schema.json`).
- **Release com proveniência in-toto e ZIP reprodutível** (`.github/workflows/release.yml`, `scripts/pack_plugin.py`, linhas 119-125).
- **Persona de contradição baseada em TRIZ** no primeiro estágio da revisão (`agents/inventive_catalyst.md`; `skills/egm-review/SKILL.md`, estágio 5).
- **Regras anti-bajulação aplicadas como contrato**: lista de adjetivos e desculpas proibidos e "liderar pelo que está errado" (`resources/execution_instructions.md`, "Adversarial Rigor").
