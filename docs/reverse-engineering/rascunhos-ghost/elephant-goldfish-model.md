<!-- rascunho GhostCLI; modelo: gpt-6-astra; repo elephant-goldfish-model @ f2211869d31deaff59d2b478b824bf82fd7a6f6a 2026-12-01 17:28:30 -0800; resumo 146579 chars; gerado em 2026-12-02T11:43:48.771Z; NAO conferido no codigo -->
# Relatório de Engenharia Reversa: elephant-goldfish-model

## 1. Identificação

- **Nome do repositório:** elephant-goldfish-model (`README.md`)
- **Commit analisado:** f2211869d31deaff59d2b478b824bf82fd7a6f6a, datado de 2026-12-01 17:28:30 -0800 (Resumo do Repositório)
- **Licença:** Apache License 2.0 (`LICENSE`)
- **Origem e aviso legal:** O projeto é licenciado sob Apache 2.0 e contém o aviso "This is not an officially supported Google product" (`LICENSE`, `README.md`). Os arquivos-fonte incluem cabeçalhos de copyright da "Google LLC" (`pyproject.toml`, `docs/claude.md`).
- **Total de arquivos versionados:** 295 (Resumo do Repositório)

## 2. Propósito e público

O Elephant-Goldfish Model (EGM) é um plugin de código aberto para assistentes de IA focado no desenvolvimento de software orientado por especificações (Spec-Driven Development) (`README.md`, `docs/getting_started.md`). O propósito central é permitir que os usuários desenvolvam ideias com contexto profundo e revisem documentos com "olhos frescos", sem viés de conversas anteriores (`README.md`).

O modelo baseia-se em três papéis fundamentais (`README.md`, `docs/index.md`):
- **Elephant (Elefante):** Mantém o contexto do projeto, requisitos e decisões anteriores para explorar o problema e rascunhar a especificação (`README.md`).
- **Goldfish (Peixe Dourado):** Revisores que examinam o rascunho e o material-fonte referenciado sem acesso ao histórico da conversa anterior, ajudando a expor suposições não declaradas e pontos cegos (`README.md`).
- **You (Você/Humano):** Responsável por tomar as decisões arquiteturais, resolver trade-offs e aprovar a especificação antes da implementação (`README.md`, `docs/index.md`).

O público-alvo são engenheiros de software e equipes que utilizam LLMs para codificação e design de sistemas, buscando reduzir retrabalho e alucinações através de documentação de design rigorosa (`docs/index.md`, `docs/faq.md`). A filosofia dita explicitamente que "Humans Own the Outcomes" (Humanos detêm os resultados) e que a IA é apenas uma parceira de exploração e revisão (`CONTRIBUTING.md`, `docs/index.md`).

## 3. Arquitetura e stack

A arquitetura do repositório é dividida entre o núcleo do plugin (instruções, personas, padrões), adaptações para múltiplos hospedeiros (harnesses), infraestrutura de testes e um site de documentação (`docs/harnesses.md`, Resumo do Repositório).

**Stack Tecnológica:**
- **Linguagens principais:** Python (`.py`), Markdown (`.md`), TypeScript/JavaScript (`.ts`, `.mjs`, `.cjs`), YAML/JSON (configuração) (Resumo do Repositório).
- **Site de Documentação:** Construído com Astro (`^7.4.12`), utilizando o tema Starlight (`@astrojs/starlight ^0.42.10`), Material Web Components (`@material/web 2.5.0`), e processamento de Markdown via unified/remark. Requer Node.js `>=22.23.4` (`site/package.json`).
- **Testes e Qualidade (Python):** pytest (`9.0.3`), pyyaml (`6.0.3`), e ruff (`0.17.4`) para linting (`pyproject.toml`).
- **Empacotamento e Distribuição:** Scripts em Python puro (biblioteca padrão) para gerar pacotes ZIP determinísticos (`scripts/pack_plugin.py`, `docs/directory.md`).

**Estrutura de Diretórios Principais:**
- `skills/`: Contém as definições de habilidades (workflows) como brainstorm, draft, review, etc. Cada habilidade possui um `SKILL.md`, cenários de teste (`test_scenarios.yaml`) e agentes associados (Resumo do Repositório, `CONTRIBUTING.md`).
- `agents/`: Personas canônicas e agnósticas de hospedeiro, escritas em Markdown, carregadas pelos subagentes durante as revisões (`docs/claude.md`, `docs/harnesses.md`).
- `resources/`: Instruções de execução autoritativas e rubricas/padrões de documentos (ex: Heilmeier standard, feature-spec-standard) (`resources/README.md`).
- `adapters/`, `.claude-plugin/`, `.codex-plugin/`, `.cursor-plugin/`, `com.github.copilot/`, `.windsurf/`, `.gemini/`: Manifestos e adaptadores específicos para cada ambiente de IA suportado ou experimental (`docs/harnesses.md`, Resumo do Repositório).
- `tests/`: Suítes de testes unitários e de integração (`pyproject.toml`, Resumo do Repositório).

O manifesto raiz `plugin.json` atua como fonte canônica para identidade, versão e metadados, seguindo o formato portátil Agent Plugins 1.0.0 (`docs/harnesses.md`).

## 4. Funcionalidades principais

O sistema opera através de "habilidades" (skills) invocáveis que não precisam necessariamente seguir uma sequência estrita, embora exista um fluxo de trabalho principal (`README.md`, `docs/getting_started.md`):

- **Brainstorm (`egm-brainstorm`):** Sessão de ideação inicial que gera um enxame de revisores Goldfish para estressar o conceito e produzir um artefato `concepts_brief.md` (`README.md`, `docs/getting_started.md`).
- **Draft (`egm-draft`):** Converte o brief ou notas existentes em um documento de design formal (`design_draft.md`), pausando após cada seção para feedback humano no chat (`README.md`, `docs/getting_started.md`).
- **Review (`egm-review`):** Realiza uma revisão multiestágio de um documento de design usando agentes Goldfish em sessões de contexto zero para validar completude, clareza e prontidão de implementação (`README.md`, `docs/getting_started.md`).
- **Resolve (`egm-resolve`):** Auxilia no processamento das descobertas da revisão e no acordo sobre mudanças (`README.md`).
- **Review Loop (`egm-review-loop`):** Executa um grupo configurado de revisores para uma tarefa específica, permitindo escolher revisores e padrões para documentos que não sejam especificações de software (`README.md`).
- **Drift Report (`egm-drift-report`):** Compara documentos de design salvos com o código-fonte atual para reportar divergências, deixando a decisão de atualização (código vs. documento) para o humano (`README.md`, `docs/getting_started.md`).
- **Bootstrap (`egm-bootstrap`):** Gera automaticamente uma hierarquia de arquivos README em uma base de código existente através de sumarização recursiva bottom-up, estabelecendo contexto para o Elefante (`README.md`, `docs/getting_started.md`).
- **Lite (`egm-lite`):** Fluxo acelerado para iterações pequenas, revisões de especificações, refatorações e correções de bugs (`README.md`).

## 5. Modelo de extensão, integrações e APIs expostas

O EGM não expõe uma API REST tradicional, mas funciona como um plugin extensível integrado a múltiplos assistentes de IA (harnesses) através de seus respectivos sistemas de plugins e ferramentas nativas de delegação de subagentes (`docs/harnesses.md`).

**Hospedeiros Suportados e Integrados:**
- **Antigravity (agy CLI, App, IDEs):** Instalação via `agy plugin install`. Utiliza `invoke_subagent` para delegação e suporta aninhamento (`README.md`, `docs/harnesses.md`).
- **Claude Code e Claude Cowork:** Instalação via marketplace. Utiliza adaptadores em `.claude-plugin/agents/` que definem restrições de ferramentas (`tools: [Read, Grep, Glob]`) e isolamento de contexto (`omitClaudeMd: true`). Suporta aninhamento de até 3 níveis por padrão (`docs/claude.md`, `docs/harnesses.md`).
- **Codex CLI e ChatGPT Desktop/Work:** Instalação via marketplace ou upload de pacote. Depende de ferramentas nativas `spawn_agent` com parâmetros como `fork_context: false` ou `fork_turns: "none"` para garantir o isolamento Goldfish. Se indisponíveis, a revisão deve ser interrompida (`docs/codex.md`, `docs/harnesses.md`).
- **GitHub Copilot CLI (Experimental):** Adaptador em `com.github.copilot/agents/`. Utiliza delegação nativa customizada onde o perfil de entrada permite `agent` e `edit`, e os revisores permitem apenas `read` e `search` (`docs/copilot.md`).
- **Cursor (Experimental):** Adaptador em `.cursor-plugin/`. Revisores declaram `readonly: true` e `permissionMode: readonly` (`docs/cursor.md`).
- **OpenCode V1 (Experimental):** Instalador Python dedicado (`adapters/opencode/install.py`). Utiliza a ferramenta `task` V1. Revisores negam todas as ferramentas exceto `read` e `glob` (incluindo negação explícita de `grep` para evitar bypass de permissões de arquivos `.env`) (`docs/opencode.md`).
- **omp e Muse:** Suporte via manifestos compatíveis com Claude ou instalação local (`docs/harnesses.md`, `docs/muse.md`).
- **Windsurf:** Presença de regras e workflows dedicados no diretório `.windsurf/` (Resumo do Repositório).

**Extensibilidade:**
Novas habilidades podem ser adicionadas criando diretórios em `skills/` com um `SKILL.md` contendo frontmatter YAML válido (`name`, `description`, `disable-model-invocation`), cenários de teste (`test_scenarios.yaml`) e instruções de verificação (`TEST.md`) (`CONTRIBUTING.md`). Novas personas de revisão exigem a criação do arquivo em `agents/` e, para Claude, um adaptador correspondente em `.claude-plugin/agents/` registrado no `plugin.json` (`docs/harnesses.md`).

## 6. Estado, persistência e memória

O EGM segue estritamente o princípio "Artifact-First UX": propostas, rascunhos e revisões pertencem a arquivos dedicados no sistema de arquivos, não sendo despejados em fluxos de chat (`CONTRIBUTING.md`).

- **Persistência de Artefatos:** Briefs, rascunhos e relatórios são escritos no diretório de trabalho do usuário. O caminho pode ser sobrescrito definindo `EGM artifact directory: <path>` no prompt ou nos arquivos de instrução do agente (`CLAUDE.md` ou `AGENTS.md`). Caminhos relativos são resolvidos contra o diretório de trabalho. Se o caminho resolver para fora do diretório de trabalho (após seguir links simbólicos), o sistema exige confirmação humana antes de criar pastas ou escrever arquivos (`docs/claude.md`, `docs/codex.md`, `docs/harnesses.md`).
- **Memória dos Agentes:** Não há configuração de memória persistente para os revisores. Os revisores Goldfish operam intencionalmente sem o histórico da conversa pai, sem raciocínio privado e sem acesso a serviços de memória configurados pelo hospedeiro (`docs/claude.md`, `docs/codex.md`).
- **Estado de Sessão:** O bloco de rascunho por sessão (scratchpad) não é considerado o diretório de artefatos, pois pertence a uma única sessão, enquanto os entregáveis devem sobreviver a ela (`docs/claude.md`).

## 7. Segurança, isolamento e permissões

A segurança e o isolamento são focados na prevenção de vazamento de contexto (para garantir a eficácia da revisão Goldfish) e na restrição de capacidades dos subagentes.

- **Isolamento de Contexto (Goldfish):** Para cada revisão independente, um novo subagente nativo deve ser gerado. É proibido bifurcar a conversa ou retomar um revisor anterior. Apenas a tarefa, o alvo, os caminhos de persona/padrão e o contexto Goldfish explicitamente fornecido são passados; o histórico de deliberação do pai não deve ser copiado (`docs/claude.md`, `docs/copilot.md`).
- **Restrição de Ferramentas (Tool Allowlisting):**
  - No **Claude Code**, os adaptadores de revisão restringem as ferramentas a `[Read, Grep, Glob]`. Eles não podem editar arquivos, executar comandos shell ou usar conectores MCP da sessão. O adaptador sintetizador recebe `[Agent, Read, Grep, Glob, Write]`, mas também não possui shell ou MCP. O orquestrador de bootstrap recebe permissões adicionais incluindo `Bash` e `Edit` para descoberta local (`docs/claude.md`).
  - No **OpenCode**, revisores têm `grep` explicitamente negado porque suas buscas contornam as regras de leitura por arquivo do hospedeiro (incluindo exclusões de `.env`). Leitura de recursos MCP (`mcp:*`) também é negada na verificação de permissão (`docs/opencode.md`).
  - No **Copilot**, revisores permitem apenas `read` e `search` (`docs/copilot.md`).
  - No **Cursor**, revisores declaram modo somente leitura (`docs/cursor.md`).
- **Permissões de Sistema de Arquivos:** O isolamento de contexto não equivale a isolamento de sistema de arquivos. Revisores podem ler arquivos acessíveis. Em execuções headless no Claude Code, o usuário deve conceder acesso de leitura explícito aos diretórios do plugin (`agents/`, `docs/`, `resources/`, `skills/`) via regras de permissão absolutas, mantendo o acesso de escrita limitado ao projeto e ao diretório de saída pretendido (`docs/claude.md`).
- **Limitações de Isolamento Hospedeiro:** O isolamento de contexto fresco não garante que o hospedeiro omita seus arquivos de instrução (ex: `AGENTS.md` do projeto). Problemas conhecidos relatam injeção de instruções de projeto/usuário apesar de flags de isolamento em versões específicas do Codex CLI e Antigravity (`docs/codex.md`, `docs/harnesses.md`).
- **Políticas de Contribuição:** Pull Requests autônomos por IA são estritamente proibidos sem revisão, teste e aprovação humanos explícitos. Todos os PRs exigem cobertura pelo CLA do Google (`AGENTS.md`, `CONTRIBUTING.md`).

## 8. Observabilidade, testes, CI e maturidade

- **Infraestrutura de CI/CD:** O repositório utiliza GitHub Actions com workflows dedicados para testes (`tests.yml`), deploy do site (`deploy-site.yml`), releases (`release.yml`), triagem e revisão de PRs (`pr-triage-review.yml`, `pr-scope-advisory.yml`), scorecards de segurança (`scorecard.yml`), e verificações nativas para Copilot, Cursor e OpenCode (Resumo do Repositório).
- **Releases e Proveniência:** O processo de release gera rascunhos automáticos quando a versão muda no `main`. Inclui empacotamento ZIP determinístico, geração de `SHA256SUMS` e assinatura de atestação de proveniência (in-toto/SLSA) usando `id-token: write` e `attestations: write` do GitHub Actions. A publicação manual exige verificação dessas assinaturas via `gh attestation verify` (`docs/releases.md`).
- **Testes:**
  - **Unitários:** Executados via `pytest tests/unit` (configurado em `pyproject.toml`). Validam metadados, integridade de links, formatação de tabelas Markdown, limites de carregamento de skills, adaptadores offline (Copilot, Cursor, OpenCode) e lógica de scripts de CI (`tests/unit/`, `docs/copilot.md`, `docs/cursor.md`).
  - **Integração:** Testes opt-in que invocam CLIs hospedeiras reais e inspecionam transcrições/traces (ex: banco de dados SQLite do Cursor, exports JSONL do OpenCode) para verificar isolamento de revisores e leituras obrigatórias. Consomem cota de modelos e requerem autorização explícita (`tests/integration/`, `docs/cursor.md`, `docs/opencode.md`, `docs/privacy.md`).
  - **Cenários Comportamentais:** Cada skill deve incluir um arquivo `test_scenarios.yaml` co-localizado e instruções em `TEST.md` (`CONTRIBUTING.md`).
- **Observabilidade e Auditoria:** Scripts dedicados verificam traces de execução para garantir que revisores filhos realmente leram os arquivos de persona e alvo exigidos antes de responder, rejeitando resumos de conclusão escritos pelo agente pai como evidência insuficiente (`docs/codex.md`, `docs/opencode.md`). Há também um workflow diário para reportar PRs com CLA não assinado (Resumo do Repositório, `CONTRIBUTING.md`).
- **Maturidade:** O projeto encontra-se em fase pré-1.0. Mudanças incompatíveis em workflows ou nomes de skills são permitidas com incremento de versão minor, enquanto a versão 1.0 exigirá um contrato estável (`docs/releases.md`). Vários adaptadores (Copilot, Cursor, OpenCode) são marcados explicitamente como experimentais, com verificações de workflow e isolamento pendentes (`docs/copilot.md`, `docs/cursor.md`, `docs/opencode.md`).

## 9. Limitações e lacunas observadas

- **Dependência Crítica de Subagentes:** As revisões Goldfish exigem obrigatoriamente a capacidade do hospedeiro de criar contextos de subagentes frescos. Se o hospedeiro não suportar isso (ex: Antigravity IDE standalone ou certas sessões do ChatGPT Work), as skills de revisão interrompem a execução em vez de simular revisores no contexto pai (`docs/harnesses.md`, `README.md`).
- **Vazamento de Instruções do Hospedeiro:** O isolamento de conversação não garante o isolamento de arquivos de instrução do sistema/projeto. Foi documentado que o Codex CLI 0.166.0 e o Antigravity CLI injetaram arquivos `AGENTS.md` e `GEMINI.md` nos revisores apesar das configurações de isolamento (`docs/codex.md`, `docs/harnesses.md`).
- **Falta de Isolamento de Sistema de Arquivos:** O contexto fresco não cria um sandbox de sistema de arquivos. Revisores podem ler qualquer arquivo acessível ao hospedeiro, o que pode expor descobertas anteriores se não for gerenciado adequadamente (`docs/claude.md`, `docs/codex.md`).
- **Status Experimental de Hospedeiros:** Adaptadores para GitHub Copilot CLI, Cursor e OpenCode permanecem não verificados quanto à execução de workflow ao vivo e isolamento real. O suporte a eles não está estabelecido oficialmente (`docs/copilot.md`, `docs/cursor.md`, `docs/opencode.md`).
- **Regressões em Hospedeiros Específicos:** O suporte ao Muse enfrentou regressões nas versões 1.4.15 e 1.4.24, onde o despacho de subagentes genéricos falhou com erros HTTP 400 relacionados a esquemas JSON recursivos não suportados (`docs/muse.md`).
- **Limitações de Rede e URLs:** Revisores no Claude Code não podem abrir URLs. Documentação online deve ser salva como arquivo local no workspace antes de ser passada como contexto (`docs/claude.md`).
- **Não substitui julgamento humano:** Uma revisão Goldfish não substitui testes automatizados nem o julgamento humano (`README.md`).

## 10. Multiagente, celular/remoto e outras superfícies

- **Orquestração Multiagente:** O sistema utiliza uma arquitetura multiagente complexa. Um agente "Sintetizador" (Synthesizer) pode gerar e gerenciar múltiplos revisores simultaneamente. No Claude Code, o aninhamento de subagentes é permitido até 3 níveis por padrão. Em ambientes onde o aninhamento não é suportado (como Codex ou Claude Cowork), o contexto principal deve despachar os revisores diretamente e coletar os resultados sequencialmente ou em paralelo dentro do mesmo estágio (`docs/claude.md`, `docs/harnesses.md`).
- **Superfícies Remotas e Nuvem:** O plugin suporta superfícies de nuvem, como Claude Cowork e ChatGPT Work, além de instalações locais via CLI. Para o ChatGPT desktop, a listagem do plugin é restrita apenas ao aplicativo desktop (`docs/claude.md`, `docs/codex.md`, `docs/harnesses.md`).
- **Suporte Móvel/Celular:** [NÃO CONSTA NO RESUMO].
- **Outras Superfícies (IDEs e Editores):** Além de CLIs, o EGM fornece integrações ou regras para editores e plataformas como Visual Studio Code (via Antigravity for IDEs e configurações experimentais para Copilot), Windsurf (com workflows dedicados em `.windsurf/workflows/`) e Cursor (`docs/harnesses.md`, Resumo do Repositório).

## Funcionalidades marcantes

- **Metáfora Cognitiva Aplicada à Engenharia de Software:** A tradução prática dos conceitos de "Elefante" (retenção total de contexto para design) e "Peixe Dourado" (amnésia intencional para revisão imparcial) em um framework automatizado de validação de especificações (`README.md`, `docs/index.md`).
- **Arquitetura de Plugin Universal Agnóstica:** A manutenção de um único conjunto de skills e personas canônicas (`skills/`, `agents/`) que é dinamicamente adaptado via manifests e wrappers específicos para mais de 8 ecossistemas de IA distintos (Claude, Codex, Copilot, Cursor, OpenCode, Windsurf, omp, Muse), evitando forks de texto (`docs/harnesses.md`).
- **Provas Criptográficas de Proveniência de Release:** O pipeline de CI gera atestações de proveniência assinadas (in-toto) vinculadas ao workflow do GitHub Actions, permitindo que os usuários verifiquem criptograficamente a origem e integridade dos pacotes ZIP baixados antes da instalação (`docs/releases.md`).
- **Verificação Forense de Isolamento de Agentes:** Em vez de confiar no resumo do agente pai, o repositório inclui scripts de integração que inspecionam bancos de dados SQLite internos (Cursor) e traces JSONL (OpenCode) para provar matematicamente que o subagente filho executou as leituras obrigatórias e não herdou o contexto do pai (`docs/cursor.md`, `docs/opencode.md`).
- **Detecção Automatizada de Drift Arquitetural:** A habilidade `egm-drift-report` fornece um mecanismo embutido para escanear diretórios de design e compará-los com o código-fonte ativo, alertando sobre a dessincronização entre a especificação aprovada e a implementação real (`README.md`, `docs/getting_started.md`).
