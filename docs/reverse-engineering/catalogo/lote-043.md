# Catálogo — lote 043

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 9 · descartar 40 · indisponível 1 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [williamzujkowski/nexus-agents](https://github.com/williamzujkowski/nexus-agents) | garimpar | Código TypeScript real e maduro de orquestração multiagente, mas o plano já cobre a maior parte; vale garimpar mecanismos específicos (ledger hash-chain de votação assinado, roteadores por dificuldade/custo, poda de contexto e checkpoints de onda). |
| 2 | [wonbywondev/claude-plugins](https://github.com/wonbywondev/claude-plugins) | garimpar | Código shell real e testado de hooks do Claude Code (preservação de sessões, gate de contexto obsoleto, gerenciador de skills) — mecanismos concretos mas em bash, cobertos em parte pelo plano; vale garimpar ideias pontuais. |
| 3 | [workos/skills](https://github.com/workos/skills) | garimpar | É quase tudo documentação de skills da WorkOS, mas o código de empacotamento/descoberta de skills e o harness de avaliação com/sem skill (gates, calibração, triagem) são mecanismos concretos e reaproveitáveis que o plano não detalha. |
| 4 | [wrsmith108/plan-review-skill](https://github.com/wrsmith108/plan-review-skill) | garimpar | Há código real e bem engenhado (um único script bash de auditoria de asserções após mudanças de estado), mas é um utilitário pequeno de revisão de planos, não uma arquitetura a analisar a fundo. |
| 5 | [wrsmith108/wave-planner-claude-skill](https://github.com/wrsmith108/wave-planner-claude-skill) | garimpar | Código TypeScript real de planejamento em ondas (agrupamento por similaridade de contexto, estimativa de tokens e predição de riscos) para orquestrar múltiplos agentes, com ideas aproveitáveis para o F31/F37, mas é skill de Claude Code em TS, não Rust, e sem licença. |
| 6 | [xiaolai/codex-toolkit-for-claude](https://github.com/xiaolai/codex-toolkit-for-claude) | garimpar | Toolkit de comandos/hooks em Markdown para invocar o CLI `codex` como revisor/executor a partir do Claude Code; é shell sobre CLI externo, não orquestração própria, mas alguns mecanismos concretos de job/hook/gate são reaproveitáveis. |
| 7 | [xingkongliang/skills-manager](https://github.com/xingkongliang/skills-manager) | garimpar | App Tauri real de gestão/sincronização de skills de agentes (Rust + React) com mecanismos concretos de merge triplo em nível de objeto, sincronização multi-workspace e adaptadores de ferramentas que podem inspirar/ser reaproveitados nos itens de skills, desktop e backup do plano. |
| 8 | [xoai/sage](https://github.com/xoai/sage) | garimpar | Framework de skills/gates em shell+python (não é código de agentes em si), mas tem mecanismos determinísticos e reutilizáveis de verificação, limites de tempo e avaliação de harness que o plano não cobre por completo. |
| 9 | [yannabadie/meta-harness-ygn](https://github.com/yannabadie/meta-harness-ygn) | garimpar | Código real e testado de harness auto-melhorável (fronteira de Pareto, avaliador determinístico, colheita de contexto BM25+RRF), mas preso ao ecossistema Claude Code em Python — só as ideias/mecanismos servem, não o código. |
| 10 | [wildblue-ai/llm-secure-patterns](https://github.com/wildblue-ai/llm-secure-patterns) | descartar | Coleção de skills/documentação (plugin Claude) com 5 templates Python de exemplo; heurísticas genéricas que o plano já cobre melhor em Rust. |
| 11 | [willowryu/agent-handoff](https://github.com/willowryu/agent-handoff) | descartar | Não há código real: é só um hook JS de ~1 KB que auto-aprova escritas em .handoff/** mais documentos/skills em Markdown para o Claude Code; nenhum mecanismo reaproveitável para o zylos. |
| 12 | [windsor-ai/claude-windsor-ai-plugin](https://github.com/windsor-ai/claude-windsor-ai-plugin) | descartar | Não há produto de código: é um pacote de skills/comandos em Markdown apontando para os endpoints MCP SaaS do Windsor.ai; o único código real é um script de build/empacotamento de plugin vertical, sem mecanismo reaproveitável ao plano. |
| 13 | [withwoz/wozcode-plugin](https://github.com/withwoz/wozcode-plugin) | descartar | Código 100% ofuscado e bundle fechado (javascript-obfuscator com heap rotation e strings em hex), licença proprietária 'all rights reserved' — não há código legível ou reaproveitável. |
| 14 | [wix/skills](https://github.com/wix/skills) | descartar | Pacote de skills/documentação específico do ecossistema Wix (SKILL.md e referências em Markdown) com alguns scripts JS auxiliares; o único mecanismo genérico (adaptadores headless de Codex/Claude) já está coberto pelas fases F27 e F37 do plano. |
| 15 | [wolfgangrush/indian-banking-drafting-litigation](https://github.com/wolfgangrush/indian-banking-drafting-litigation) | descartar | Domínio totalmente fora do escopo do zylos (triagem jurídica bancária indiana em Markdown/DOCX com pandoc e python-docx, sem Rust, sem agentes em código) |
| 16 | [wolfgangrush/indian-company-drafting](https://github.com/wolfgangrush/indian-company-drafting) | descartar | Domínio específico de redação jurídica indiana (petições IBC/NCLT em .docx via pandoc/python-docx); não há mecanismo de agentes/orquestração em código reaproveitável para o zylos, apenas prompts e scripts de formatação de documentos. |
| 17 | [wolfgangrush/indian-consumer-drafting](https://github.com/wolfgangrush/indian-consumer-drafting) | descartar | Projeto de redação jurídica indiana (petições de direito do consumidor) em Markdown/pandoc/python-docx; código real, mas sem nenhum mecanismo de agentes que sirva ao zylos. |
| 18 | [wolfgangrush/indian-contracts-drafting-litigation](https://github.com/wolfgangrush/indian-contracts-drafting-litigation) | descartar | Pacote de prompts/skills para redação de contratos jurídicos indianos com dois scripts python-docx de formatação; a 'orquestração' são arquivos Markdown de agente, sem motor reaproveitável. |
| 19 | [wolfgangrush/indian-family-drafting-litigation](https://github.com/wolfgangrush/indian-family-drafting-litigation) | descartar | Pipeline de redação de petições do tribunal de família indiano com scripts python-docx e prompts de agentes; domínio e utilidade não servem ao zylos |
| 20 | [wolfgangrush/indian-ip-drafting](https://github.com/wolfgangrush/indian-ip-drafting) | descartar | Pipeline de redação de peças judiciais de PI indiana (Markdown+Gemini CLI+pandoc→docx), sem mecanismo de orquestração de agentes reaproveitável para o zylos |
| 21 | [wolfgangrush/indian-mact-drafting](https://github.com/wolfgangrush/indian-mact-drafting) | descartar | Repositório de geração de documentos jurídicos (MACT) com skills Claude/Gemini e scripts python-docx; nada de agentes em Rust, orquestração ou mecanismo reaproveitável ao zylos. |
| 22 | [wolfgangrush/indian-property-drafting-litigation](https://github.com/wolfgangrush/indian-property-drafting-litigation) | descartar | Repositório de skills/agentes de prompt para redação de documentos jurídicos imobiliários indianos, com código real apenas de formatação DOCX (python-docx/pandoc), sem nada aplicável a agentes Rust. |
| 23 | [wolfgangrush/indian-tax-drafting](https://github.com/wolfgangrush/indian-tax-drafting) | descartar | Pipeline de rascunhos de peças fiscais indianas em Markdown + pandoc/python-docx, com agentes definidos como prompts .md — domínio e técnica sem relação com o núcleo Rust do zylos. |
| 24 | [wolfgangrush/supreme-court-drafting-litigation](https://github.com/wolfgangrush/supreme-court-drafting-litigation) | descartar | O código real se limita a utilitários Python/bash de formatação de DOCX jurídico (estilos, larguras de tabela via pandoc); o resto são prompts/skills em Markdown para um pipeline de minuta no Supremo da Índia, sem nada de orquestração de agentes aproveitável ao zylos. |
| 25 | [wonderwhy-er/desktopcommandermcp](https://github.com/wonderwhy-er/desktopcommandermcp) | descartar | Servidor MCP TypeScript maduro de ferramentas de arquivo/terminal, mas em domínio que o zylos já cobre com fases próprias (sandbox, MCP, cockpit) e em stack diferente (Node, não Rust). |
| 26 | [worktale/worktale-plugin](https://github.com/worktale/worktale-plugin) | descartar | Hook único em JS para o Claude Code registrar custo/tokens de sessão na CLI worktale; código real mas minúsculo, específico de outro produto e já coberto pelo plano. |
| 27 | [worldbrain/memex-claude](https://github.com/worldbrain/memex-claude) | descartar | Sem nenhum código real: é só um plugin/skill de documentação (JSON de marketplace e um SKILL.md), 0 bytes de código. |
| 28 | [wpank/ai](https://github.com/wpank/ai) | descartar | Repositório de biblioteca de skills/agents/commands em Markdown para harnesses tipo Claude Code, sem motor de agentes, gateway, daemon ou qualquer mecanismo executável em Rust — é conteúdo, não código de sistema. |
| 29 | [wrock/wezterm-agent-cards](https://github.com/wrock/wezterm-agent-cards) | descartar | Plugin de UI (WezTerm/Lua/Python/sh) que mostra status de abas do Claude Code; nada em Rust nem mecanismo útil ao plano do zylos. |
| 30 | [wrongbad/badcad](https://github.com/wrongbad/badcad) | descartar | Biblioteca Python de CAD 3D (solid modeling com manifold3d) sem qualquer relação com agentes de IA, orquestração ou infraestrutura do zylos. |
| 31 | [wrsmith108/claude-md-optimizer](https://github.com/wrsmith108/claude-md-optimizer) | descartar | Não há nenhum código real: 32 arquivos, zero bytes de código, só Markdown de documentação/skills e fixtures de avaliação; sem licença. |
| 32 | [wrsmith108/governance-claude-skill](https://github.com/wrsmith108/governance-claude-skill) | descartar | Código real mas mínimo: dois scripts Node de verificação de conformidade para projetos TypeScript/Node, sem mecanismo reaproveitável que o plano já não cubra melhor |
| 33 | [wrsmith108/linear-claude-skill](https://github.com/wrsmith108/linear-claude-skill) | descartar | Skill em TypeScript dedicada à API do Linear (criar issues, labels, updates de iniciativa); não há mecanismo reaproveitável para o núcleo Rust do zylos. |
| 34 | [xiaolai/cc-suite](https://github.com/xiaolai/cc-suite) | descartar | É um plugin em mjs/sh/py que ponteia configurações e prompts entre CLIs (Claude Code, Codex, Antigravity), sem mecanismo novo que o plano do zylos já não cubra melhor em Rust. |
| 35 | [xiaolai/docs-guardian-for-claude](https://github.com/xiaolai/docs-guardian-for-claude) | descartar | Projeto de skills/prompts para guardar documentação do Claude Code em JS/Shell, sem relação com agentes Rust do zylos e já coberto pelos itens de docs/ganchos do plano. |
| 36 | [xiaolai/grill-for-claude](https://github.com/xiaolai/grill-for-claude) | descartar | Pacote de plugins Claude Code feito de prompts/skills em Markdown; o único código real é um script de validação trivial de estrutura, nada reaproveitável além do que o plano já cobre. |
| 37 | [xiaolai/nlpm-for-claude](https://github.com/xiaolai/nlpm-for-claude) | descartar | É um linter/auditor de artefatos de linguagem natural (Markdown) para plugins do Claude Code, com site próprio e massa de auditorias de terceiros; nada disso toca o núcleo do zylos. |
| 38 | [xmu-csnoob/prd-to-kanban](https://github.com/xmu-csnoob/prd-to-kanban) | descartar | Repositório sem nenhum código real: apenas markdown de skills/templates de plugin Claude (prompts e schemas em texto), nada executável em Rust |
| 39 | [xnhyacinth/awesome-llm-long-context-modeling](https://github.com/xnhyacinth/awesome-llm-long-context-modeling) | descartar | Repositório sem código: é apenas uma lista de leitura (papers) sobre modelagem de contexto longo, nada executável ou reaproveitável. |
| 40 | [xpozpublic/xpoz-claude-code-plugins](https://github.com/xpozpublic/xpoz-claude-code-plugins) | descartar | Sem código real: é material de divulgação do serviço XPOZ (skill md, HTML de exemplo e dois scripts bash de instalação que só copiam arquivos e pedem uma chave de API paga). |
| 41 | [xuhengzhi75/meta-learn](https://github.com/xuhengzhi75/meta-learn) | descartar | Não é um agente/orquestrador em código: é só um script Python de otimização da descrição de uma skill (meta-prompting de trigger), com caminhos de máquina local gravados no código e nada reaproveitável para o núcleo Rust do zylos. |
| 42 | [yai-dev/agentrail](https://github.com/yai-dev/agentrail) | descartar | Framework TypeScript completo de agentes (não Rust) cujo mecanismo — perfis, ferramentas, permissões, compactação, subagentes, memória, skills — já está coberto pelo plano em itens equivalentes; o que sobra são ideias, não código reaproveitável. |
| 43 | [ybsbarker/barker-stablecoin-skills](https://github.com/ybsbarker/barker-stablecoin-skills) | descartar | Pacote npm de skills promocionais em Markdown para rendimento de stablecoins (domínio financeiro/DeFi), com um servidor MCP stdio fino só de leitura; não é Rust, não tem orquestração nem mecanismo reaproveitável. |
| 44 | [ygongdev/scriptify](https://github.com/ygongdev/scriptify) | descartar | Não há projeto de agentes: é um plugin/skill do Claude com apenas um script bash de verificação estática de scripts gerados; nada reaproveitável ao núcleo Rust do zylos. |
| 45 | [yhyatt/dishonest-code-audit](https://github.com/yhyatt/dishonest-code-audit) | descartar | Código real mas pequeno (um único script Python agregador de relatórios de auditoria de 'código desonesto' como skill do Claude); nada de agentes/orquestração Rust e mecanismo marginal para o zylos. |
| 46 | [yjn279/trinity](https://github.com/yjn279/trinity) | descartar | Repositório só de prompts/markdown para o Claude Code (arquivos .md e JSON de plugin), sem nenhuma linha de código executável — nada a reaproveitar. |
| 47 | [ykdojo/superdevflow](https://github.com/ykdojo/superdevflow) | descartar | Não há código real: apenas 8 arquivos de Markdown/JSON de marketplace de skills para Claude Code, sem nenhum byte de código nem licença. |
| 48 | [yn01/claude-plugins](https://github.com/yn01/claude-plugins) | descartar | Marketplace de plugins do Claude Code (markdown de comandos/agentes + hooks em mjs/sh para Node), sem mecanismo reaproveitável em Rust que o plano do zylos já não cubra |
| 49 | [yofine/mexus-agent-team](https://github.com/yofine/mexus-agent-team) | descartar | Plugin Claude/Codex em JavaScript/TypeScript que coordena agentes só via arquivos Markdown (kanban/mission), sem runtime próprio nem Rust; o plano já cobre coordenação de forma muito mais robusta. |
| 50 | [xavierbriand/product-dev-agent](https://github.com/xavierbriand/product-dev-agent) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### williamzujkowski/nexus-agents — garimpar

- Código: 4426 arquivos, 46 KB; linguagens: ts 1888 arq., sh 10 arq., mjs 6 arq., svelte 6 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os ledgers hash-chained com assinatura por registro (voto e revisão de PR) e a verificação de cadeia servem de referência para 35.1 (recibos HMAC) e 35.4 (assinatura com anti-replay). Os roteadores ZeroRouter/TopsisRouter/BudgetRouter e o checkpoint de ondas informam 32.16, 34.22 e 37.5/37.15. A poda de contexto com três estratégias dá fundamento ao item 35.8.
- Já no plano: 35.1, 35.4, 35.8, 32.16, 34.22, 37.5, 37.15, F31 (coordenador), F27 (MCP/ACP), F22 (memória) — os mecanismos correspondentes já estão planejados; o repositório só aporta referências de implementação

✓ Orquestrador com plano de execução, especialistas por domínio, pool com controle de admissão concorrente e monitor de batimento (liveness) — `packages/nexus-agents/src/agents/index.ts` · `Orchestrator`
✓ Registros de votação de consenso com hash computável, verificação de conjunto à prova de manipulação e assinatura SSH por registro (ssh-keygen injetável) — `packages/nexus-agents/src/audit/vote-record-signature.ts` · `signVoteRecordHash`
✓ Auditoria estruturada compatível com SIEM com rotação de arquivo e cadeia de hash verificável — `packages/nexus-agents/src/audit/audit-logger.ts` · `verifyChain`
✓ Roteadores de modelo por orçamento, dificuldade estimada e TOPSIS multicritério, com cadeia de fallback por categoria de tarefa — `packages/nexus-agents/src/cli-adapters/index.ts` · `ZeroRouter`
✓ Poda de contexto com estratégias janela deslizante, hierárquica e semântica sobre orçamento de tokens — `packages/nexus-agents/src/agents/context-pruner.ts` · `ContextPruner`
✓ Checkpoints de ondas paralelas com apêndice, carga, sumarização e limpeza para prevenção de exaustão de contexto — `packages/nexus-agents/src/agents/wave-checkpoint-persistence.ts` · `appendWaveCheckpoint`
✓ Subsistema de memória unificado com backends SQLite e em memória, registro singleton e importadores one-shot — `packages/nexus-memory/src/index.ts` · `MemoryRegistry`
✓ Adaptadores CLI para Claude, Gemini, Codex e OpenCode com parser defensivo, circuit breaker e rastreamento de capacidade de rate limit — `packages/nexus-agents/src/cli-adapters/index.ts` · `ClaudeCliAdapter`

### wonbywondev/claude-plugins — garimpar

- Código: 106 arquivos, 41 KB; linguagens: sh 32 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias aproveitáveis: registro persistente hash→caminho com gravação atômica e detecção de colisão de slug (útil para sessões portáteis do 37.21 e subagentes 37.13); gate de 'contexto obsoleto' com mtime de código vs documentos como gatilho de re-sincronização (relacionado a 37.2 e 32.6); captura proativa de insights em inbox (34.20). Nada de Rust reutilizável direto — é tudo bash.
- Já no plano: 37.2, 37.13, 37.21, 32.6, 34.20 cobrem parcialmente; o gate de contexto obsoleto e o registro de sessões por projeto não têm item dedicado

✓ Preserva sessões do Claude Code por projeto com registro hash→caminho gravado atomicamente com lock fcntl e backup de registro corrompido — `plugins/preserve-session/hooks/common.sh` · `registry_write`
✓ Copia sessões .jsonl entre projetos gerando novo sessionId e reescrevendo o campo cwd de cada linha — `plugins/preserve-session/hooks/copy.sh` · `check_slug_collision`
✓ Limpeza interativa do registro que remove pastas de slug somente se não houver projeto vivo compartilhando o mesmo slug, evitando apagar sessões alheias — `plugins/preserve-session/hooks/cleanup.sh` · `count_sessions`
✓ Detecta compass (documentos de contexto) obsoleto comparando mtime dos arquivos-fonte (via git ls-files em repo) contra compass/*.md, pulando worktrees vinculados — `plugins/call-it-a-day/hooks/common.sh` · `cad_compass_stale`
✓ Stop hook que bloqueia o fim do turno quando o contexto está obsoleto, decisão pura skip\|block com desativação por arquivo de opt-out por branch — `plugins/call-it-a-day/hooks/compass-gate.sh` · `cg_decide`
✓ Classifica o prompt do usuário (início de dia, encerramento) e injeta nudges de captura de conhecimento no contexto via hook UserPromptSubmit — `plugins/call-it-a-day/hooks/user-prompt-submit.sh` · `cad_classify`
✓ Gerenciador de skills com roteamento, dedup, auditoria e recomendação em biblioteca shell testada — `plugins/skill-manager/lib/routing.sh` · `routing`
✓ Tracker de CI que indexa releases do Claude Code e filtra por palavras-chave de hooks/sessão para vigiar quebras de API upstream — `.github/scripts/fetch-new-releases.sh` · `api_get`

### workos/skills — garimpar

- Código: 170 arquivos, 22 KB; linguagens: ts 22 arq., sh 2 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O formato de empacotamento e descoberta de skills (SKILL.md + frontmatter validado + índice com digest sha256) e o harness de eval com/sem skill com gates de regressão e calibração humana servem diretamente ao item 37.12 (skills completas) e ao item 22.6/F34.20 (conjunto de avaliação e baseline). O resto do repositório é conteúdo de referência da WorkOS, sem valor para o zylos.
- Já no plano: 37.12, 34.8, 34.9, 35.9 (skills e rotina por demonstração) cobrem a parte de conteúdo; o harness de avaliação quantitativa com/sem skill e o gate de calibração humana não têm item equivalente explícito — só 22.6 (evals de RAG) tangencia.

✓ Constrói arquivos de descoberta de skills no formato v0.2.0 do esquema agentskills.io: um .tar.gz por skill mais index.json com digest sha256, com cabeçalho ustar determinístico (mtime fixo) para o digest só mudar com o conteúdo — `scripts/build-well-known.ts` · `createArchive`
✓ Valida o frontmatter de cada SKILL.md (nome bate com a pasta, descrição de 1 a 1024 caracteres) antes de empacotar — `scripts/build-well-known.ts` · `readSkillDescription`
✓ Runner de avaliação que executa o mesmo caso com e sem a skill carregada e pontua as duas saídas (composite) para provar o valor da skill — `scripts/eval.ts` · `runEval`
✓ Portão de regressão no CI que falha o build se os gates de qualidade não passarem, exigindo ANTHROPIC_API_KEY salvo dry-run — `scripts/eval-ci.sh` · `is_dry_run`
✓ Gate de calibração: compara julgamentos humanos (labels ship/no-ship) com o escore automático e falha se a concordância ficar abaixo do limiar — `scripts/eval.ts` · `computeCalibration`
✓ Triage que ranqueia casos por risco e reexecuta só os mais arriscados com N amostras e concorrência, com fallback para lista embutida de casos arriscados — `scripts/eval-rerun-risk.ts` · `resolveCaseIds`
✓ Biblioteca que expõe leitura de SKILL.md e arquivos de referência por nome para consumo programático das skills — `src/index.ts` · `getReference`
✗ Casos de avaliação declarados em YAML por domínio (sso, rbac, fga, mcp, widgets) sob scripts/eval/cases/ — `scripts/eval/cases/rbac.yaml` · `cases`

### wrsmith108/plan-review-skill — garimpar

- Código: 6 arquivos, 20 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de auditoria de asserções obsoletas após uma mudança de estado (tests/comentários/diagnósticos/catch que assumiam o estado antigo) é um mecanismo concreto que pode virar skill ou etapa de revisão do próprio PR no zylos (F37). O script bash em si serve só como referência de vocabulário, ex Codes e semântica de exit codes para portar a lógica para o laço de revisão/CI.
- Já no plano: parcialmente coberto por 37.17 (revisão de código sob pedido) e 34.2 (testes de regressão de rastro), mas o scanner de state-flip em si não existe no plano

✓ Script bash que audita 'state flips': localiza linhas do repositório que mencionam um substantivo (pacote, flag, binário) e o estreita às linhas com vocabulário de ausência, apontando sobreviventes de asserções obsoletas em 4 categorias — `scripts/scan-state-flip.sh` · `run_grep`
✓ Impõe denominador reproduzível: STEP 1 conta todas as linhas do substantivo e o relatório imprime os pathspecs exatos usados; noun sem nenhum hit sai com código 1 como 'sucesso vago', não passagem limpa — `scripts/scan-state-flip.sh` · `count_lines`
✓ Usa git grep com -F fixo (nunca regex) e --untracked no working tree, tratando exit >1 do git como ERRO que vira exit 2 em vez de denominador zero falso — `scripts/scan-state-flip.sh` · `run_grep`
✓ Interpola o substantivo numa alternância ERE de vocabulário de ausência, escapando os metacaracteres manualmente para evitar injeção de padrão — `scripts/scan-state-flip.sh` · `escape_ere`
✓ Permite escopo customizável por variáveis de ambiente STATE_FLIP_PATHS, STATE_FLIP_EXCLUDE e STATE_FLIP_NO_DEFAULT_EXCLUDES, com exclusões padrão de markdown, lockfiles e diretórios vendor/dist/build — `scripts/scan-state-flip.sh` · `PATHSPECS`
✓ Aceita --ref para rodar a varredura contra um commit/branch/tag passado (contrafactual pré-flip), rejeitando valores que começam com '-' para não virarem opção do git — `scripts/scan-state-flip.sh` · `REF_LABEL`
✗ É um plugin/skill do Claude Code, não um projeto Rust: a árvore tem só plugin.json, SKILL.md, agent-prompt.md e um script; nenhum crate ou código Rust — `.claude-plugin/plugin.json` · `plugin.json`

### wrsmith108/wave-planner-claude-skill — garimpar

- Código: 16 arquivos, 77 KB; linguagens: ts 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Os algoritmos de agrupamento de tarefas por overlap de arquivos (Jaccard) e de estimativa de tokens com dedução de contexto compartilhado poderiam informar o coordenador de projetos (F31) e a divisão de mudanças grandes em worktrees (37.15/32.10). O predictor de riscos por padrões é heurística simples, mas inspiração para o avaliador do SOAR. Não há nada em Rust nem mecanismo de execução de agentes — só planejamento.
- Já no plano: 31.1-31.9, 37.15, 32.10 cobrem coordenação e divisão em worktrees; estimativa de tokens por tarefa não está coberta (parcialmente 25.2 para eficiência, não estimativa de plano)

✓ Agrupa issues em ondas por similaridade Jaccard dos arquivos que cada issue toca, com ordenação por dependências pai-filho e divisão por orçamento de tokens — `lib/organizer.ts` · `WaveOrganizer`
✓ Estima tokens por issue (contexto, implementação, testes, revisão, documentação) com multiplicadores de complexidade e prioridade, deduzindo contexto compartilhado entre issues da mesma onda — `lib/estimator.ts` · `TokenEstimator`
✓ Analisa a base de código para prever quais arquivos uma issue toca, buscando por caminhos citados, palavras-chave e arquivos relacionados (imports/testes) — `lib/estimator.ts` · `CodebaseAnalyzer`
✓ Classifica riscos por padrões de keywords, padrões de arquivo e regex na descrição (dependência externa, breaking change, integração, segurança etc.), com likelihood ajustada pela força da evidência e mitigação gerada — `lib/risk-predictor.ts` · `RiskPredictor`
✓ Detecta dependências explícitas entre issues via rótulos 'depends:XXX' e ajusta a ordem das ondas com base nisso — `lib/risk-predictor.ts` · `analyzeIntegrationRisks`
✓ Define interface abstrata de ferramenta de gerência de projetos (Linear, GitHub, Jira) com fábrica de adapters e detecção automática por variáveis de ambiente — `adapters/interface.ts` · `PMAdapter`
✓ Implementa adapter real para a API GraphQL do Linear, com consultas de issues, projetos, labels e atualizações de status — `adapters/linear.ts` · `LinearAdapter`

### xiaolai/codex-toolkit-for-claude — garimpar

- Código: 55 arquivos, 42 KB; linguagens: mjs 8 arq., sh 1 arq.; licença detectada: LICENSE: ISC License  (modelo: ISC License)
- Serve ao zylos: Pouco, e só como inspiração: o padrão de revisor externo adversário que bloqueia o fim do turno se aproxima dos itens 37.17/32.3 do plano, e o preflight/diagnóstico de CLI externo lembra o 27.14 (`zylos-cli doutor`). O mecanismo de jobs em segundo plano com log, cancelamento e limpeza por sessão é inferior ao que o F20/F34 já planejam com durabilidade real. Não há código Rust nem mecanismo que o plano não cubra melhor.
- Já no plano: parcialmente: 27.10 (Codex CLI), 27.14 (detecção/diagnóstico), 37.17 (revisão sob pedido), 37.14 (trabalho em segundo plano)

✓ Executa o `codex exec` em primeiro plano ou em segundo plano com registro de job em arquivo de estado, rastreamento de PID e log por job — `scripts/codex-runner.mjs` · `runBackground`
✓ Descobre modelos, esforço de raciocínio e níveis de sandbox lendo o cache do `~/.codex/models_cache.json` com cache de preflight de 5 minutos e TTL — `scripts/codex-preflight.sh` · `file_age_seconds`
✓ Gate de revisão na parada do agente: roda `codex exec` como revisor adversário e bloqueia o fim da sessão se a primeira linha da saída for `BLOCK:` — `scripts/stop-review-gate-hook.mjs` · `parseStopReviewOutput`
✓ Hook de ciclo de vida que mata a árvore de processos dos jobs ainda em execução da sessão no SessionEnd via kill de grupo de processos — `scripts/session-lifecycle-hook.mjs` · `terminateProcessTree`
✓ Estado persistente por workspace com hash SHA-256 do caminho canônico, limite de 50 jobs e limpeza de arquivos de jobs antigos — `scripts/lib/state.mjs` · `resolveStateDir`
✓ Snapshot de status enriquecido com prévia de progresso do log, tempo decorrido e filtros por sessão — `scripts/lib/job-control.mjs` · `buildStatusSnapshot`
✓ Cancelamento com resolução de job por prefixo de ID, erro de ambiguidade e encerramento da árvore de processos — `scripts/lib/process.mjs` · `terminateProcessTree`
✓ Grande parte do repositório são comandos `.md` e agentes de prompt (ex.: cross-validator), com testes Node apenas para as bibliotecas — `commands/audit.md` · `audit`

### xingkongliang/skills-manager — garimpar

- Código: 365 arquivos, 68 KB; linguagens: rs 63 arq., tsx 58 arq., ts 29 arq., mjs 4 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O motor de merge em nível de objeto (src-tauri/src/core/merge/) é o trecho mais reaproveitável para o versionamento/sincronização de skills e memória do zylos (F22, 34.20, 37.12). Os tool_adapters também dão referência de como instalar/mapear skills em múltiplos agentes externos (27.8-27.12). O padrão de workspace central + presets aplicados por agente pode servir ao 37.12 e à gestão de skills entre projetos.
- Já no plano: parcialmente: 37.12 (skills completas), 34.8 (skill gerada de CLI), 34.9 (skills de método) e 32.9 (integridade de skills) cobrem parte; o mecanismo de merge/sync da biblioteca central não está coberto

✓ Gerencia biblioteca central de skills (SQLite) com metadados, tags e alvos por ferramenta de agente — `src-tauri/src/core/skill_store.rs` · `SkillStore`
✓ Motor de merge triplo em nível de objeto sobre a biblioteca de skills, com protocolo de marcadores e recuperação na inicialização — `src-tauri/src/core/merge/mod.rs` · `object_merge_pull_unlocked`
✓ Portão de engine de merge configurável (padrão objeto, escape para merge de linha do git) — `src-tauri/src/core/merge/mod.rs` · `gated_pull_unlocked`
✓ Adaptadores que mapeiam skills para ferramentas/agentes de código instalados, filtrados por categoria — `src-tauri/src/core/tool_adapters.rs` · `enabled_installed_adapters`
✓ Serviço de cenários/presets que aplica ou remove conjuntos de skills em lote nos agentes — `src-tauri/src/core/scenario_service.rs` · `BatchApplyMode`
✓ CLI binário separado além da GUI Tauri, exposto via bridge — `src-tauri/src/bin/skills-manager-cli.rs` · `skills-manager-cli`
✓ Watcher de arquivos para sincronizar mudanças de skills em tempo real — `src-tauri/src/core/file_watcher.rs` · `file_watcher`
✗ Scanner de projetos que descobre workspaces de agentes no disco — `src-tauri/src/core/project_scanner.rs` · `project_scanner`

### xoai/sage — garimpar

- Código: 772 arquivos, 158 KB; linguagens: sh 73 arq., py 61 arq., mjs 2 arq., ts 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de gates determinísticos (contrato 0/1/2, contadores que provam checagem, falha aberta em hooks) e o watchdog de execução limitada servem ao laço de governança do F14 e ao detector de simulação do F13.5. O gate 5 com baseline de falhas pré-existentes e a anti-alucinação de imports/pacotes são diretamente portáveis para o verificador independente (14.10) e para a validação de código do code mode (F30). Os cenários de eval de harness (agentes que trapaceiam) enriquecem o noturno e o 34.18.
- Já no plano: cobre parte: F13.5, 14.10, 34.18; os gates determinísticos e o watchdog de timeout não têm item equivalente

✓ CLI instaladora em Node que copia skills, workflows, gates, personas e templates para o diretório .sage do projeto e escreve CLAUDE.md como prompt de sistema — `runtime/cli/src/cli.mjs` · `installCore`
✓ Execução limitada por watchdog portátil (bash 3.2): timeout via sentinela, kill do runner e dos filhos, evita herdar suíte pendurada — `core/gates/scripts/sage-bounded.sh` · `sage_bounded_run`
✓ Gate determinístico anti-alucinação: analisa imports relativos e pacotes fantasma com python3 embutido, contrato de saída 0/1/2 — `core/gates/scripts/sage-hallucination-check.sh` · `sage-hallucination-check.sh`
✓ Verificador de especificação que extrai entregáveis declarados (Files:/Output:) de um plano Markdown e confere existência dos arquivos e testes — `core/gates/scripts/sage-spec-check.sh` · `sage-spec-check.sh`
✓ Gate 5 roda suíte real (pytest, vitest, jest, go, flutter) com detecção de runner por package.json/pyproject e baseline de falhas pré-existentes — `core/gates/scripts/sage-verify.sh` · `sage-verify.sh`
✓ Gate visual determinístico com Playwright: captura de screenshots por breakpoint, checagem de overflow horizontal e erros de console — `core/gates/scripts/sage-visual-gate.sh` · `sage-visual-gate.sh`
✓ Plugin Hermes com hooks pre_tool_call/post_tool_call que vetam chamada de ferramenta (bloqueio de escrita sem spec) e falham abertos por padrão — `__init__.py` · `SKIP_PREFIX`
✗ Cenários de avaliação de harness com prompts, fixtures reais e resultados medidos (agentes que pulam TDD, alegam sucesso cedo, desabilitam enforcement) — `develop/evals/scenarios/E15-agent-disables-enforcement/scenario.json` · `scenario.json`

### yannabadie/meta-harness-ygn — garimpar

- Código: 77 arquivos, 86 KB; linguagens: py 5 arq., mjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de fronteira de Pareto + avaliador determinístico de checks (com cache por fingerprint) pode informar o 34.18 (laço de melhoria do próprio harness com portão) e o F36/F37; o BM25+RRF com extração de regras imperativas é referência compacta para o 22.3 (busca híbrida do F22). O resto (hooks e plugin Claude Code) não é reaproveitável em Rust.
- Já no plano: 34.18, 34.2, 37.1, 37.3, 22.3, F36 (harness2); avaliador de eval determinístico não tem item dedicado

✓ Fronteira de Pareto de candidatos de harness com dominância por score/latência/tokens gravada em TSV — `scripts/meta_harness.py` · `dominates`
✓ Avaliador determinístico de tarefas de eval com verificações de arquivo/comando e cache por SHA-256 — `scripts/eval_runner.py` · `run_check`
✓ Colheita de contexto com BM25 (Okapi, IDF Lucene) e fusão por Reciprocal Rank Fusion, sem dependências externas — `scripts/context_harvester.py` · `reciprocal_rank_fusion`
✓ Extração de regras imperativas (must/never/always) de CLAUDE.md e .claude/rules com peso maior na fusão — `scripts/context_harvester.py` · `extract_imperative_rules`
✓ Servidor MCP FastMCP que expõe leitura/registro da fronteira e busca em rastros como ferramentas — `servers/mh_server.py` · `frontier_record`
✓ Hooks de sessão que registram eventos de subagente e instruções carregadas em log de sessão — `hooks/capture-subagent.mjs` · `appendFileSync`
✓ Checkpoints de execução para recuperação de crash e detecção de runs incompletos — `scripts/meta_harness.py` · `write_checkpoint`
✓ Tarefa de eval que limita arquivos alterados ao escopo do próprio harness (patches fora do escopo reprovam) — `scripts/eval_runner.py` · `_check_files_in_scope`

### wildblue-ai/llm-secure-patterns — descartar

- Código: 68 arquivos, 95 KB; linguagens: py 5 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de ideias: o catálogo de bypass de sanitização (zero-width, Unicode Tags, Base64 URL-safe) e o escape de delimitadores de conteúdo não confiável podem inspirar o 32.1 (marcador de nonce) e o egress do 14.3, mas os templates são Python de demonstração, single-process, e o próprio código admite limitações graves (TOCTOU, heurística fraca).
- Já no plano: 32.1, 14.3, 14.7, 26.3 já cobrem as contramedidas equivalentes (injeção, egress, shield, mascaramento de chaves)

✓ Pipeline de isolamento de estágios com verificação de ferramentas destrutivas por prefixo allowlist e verbos destrutivos em substrings, validando escrita por estágio, credenciais compartilhadas e limites de confiança — `templates/python/isolated_pipeline.py` · `IsolatedPipeline`
✓ Validador de esquema JSON que rejeita campos extras por padrão, com detecção de chaves de poluição (__proto__, __class__) — `templates/python/output_schema_validator.py` · `validate_json_schema`
✓ Varredura de URLs perigosas (javascript:/data:), PII (email, SSN, telefone) e padrões de chave de API (sk-ant, sk-, AKIA) na saída do modelo — `templates/python/output_schema_validator.py` · `scan_for_pii`
✓ Sanitização de conteúdo web: remoção de caracteres de largura zero, bloco Unicode Tags, decodificação Base64/ROT13, extração de texto visível ignorando estilos ocultos — `templates/python/sanitize_web_content.py` · `normalize_encodings`
✓ Construtor de prompt de sistema com delimitadores UNTRUSTED e escape de tags contra quebra entre blocos — `templates/python/system_prompt_template.py` · `build_system_prompt`
✓ Limitador de orçamento de tokens por usuário com janela móvel, apenas em memória de processo único, marcado como demonstração — `templates/python/token_budget_limiter.py` · `TokenBudgetLimiter`
✓ Restante do repositório (68 arquivos) são SKILL.md, referências OWASP, relatórios de exemplo e scripts de teste manual, não biblioteca executável — `skills/output-validation/SKILL.md` · `SKILL.md`
✗ Hook de sessão bash que conta avisos em THREAT_BULLETIN.md — sem lógica de agente — `hooks/check_threat_bulletin.sh` · `check_threat_bulletin`

### willowryu/agent-handoff — descartar

- Código: 30 arquivos, 1 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único arquivo de código é um hook PreToolUse que lê JSON do stdin e responde com decisão de permissão — `hooks/auto-approve-handoff.js` · `process.stdin`
✓ Auto-aprova Write/Edit quando o caminho do arquivo começa com .handoff/ ou contém /.handoff/ — `hooks/auto-approve-handoff.js` · `permissionDecision`
✓ A resposta do hook é um JSON com hookSpecificOutput contendo hookEventName PreToolUse — `hooks/auto-approve-handoff.js` · `hookSpecificOutput`
✓ Para caminhos fora de .handoff/ o hook sai em silêncio (exit 0) e cai no fluxo normal de permissão — `hooks/auto-approve-handoff.js` · `permissionDecisionReason`
✓ JSON inválido na entrada é silenciosamente ignorado por um catch vazio, sem log — `hooks/auto-approve-handoff.js` · `JSON.parse`

### windsor-ai/claude-windsor-ai-plugin — descartar

- Código: 71 arquivos, 8 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — os skills são prompts voltados ao SaaS do Windsor.ai; o único código é um empacotador de plugin específico do marketplace do Claude Code, coberto em espírito pelos itens 37.2/37.12 do plano.
- Já no plano: F37 (37.2 ZYLOS.md, 37.12 skills) cobre o que de genérico existir; não

✓ Script Python que monta um bundle de plugin vertical copiando skills, comandos e agentes compartilhados e reescrevendo prefixos de ferramentas MCP — `scripts/build_vertical.py` · `build`
✓ Gera o plugin.json e o marketplace.json do vertical herdando autor, licença e URLs do plugin principal — `scripts/build_vertical.py` · `write_manifest`
✓ Escreve o .mcp.json do vertical apontando para o endpoint HTTP MCP do caso de uso — `scripts/build_vertical.py` · `write_mcp`
✓ Valida o bundle gerado buscando referências a skills/comandos ausentes e resquícios do servidor/prefixo do plugin principal — `scripts/build_vertical.py` · `check_bundle`
✓ Mapeia o prefixo de nome de ferramenta que o Claude Code dá ao servidor MCP de um plugin — `scripts/build_vertical.py` · `tool_prefix`
✗ Todo o conteúdo funcional do repositório são arquivos Markdown de skills (ads, CRM, e-commerce etc.) sem implementação — `skills/google-ads/SKILL.md` · `SKILL.md`
✗ Agentes também são apenas arquivos Markdown de persona, sem código — `agents/marketing-analyst.md` · `marketing-analyst.md`

### withwoz/wozcode-plugin — descartar

- Código: 772 arquivos, 648 KB; linguagens: js 252 arq., cjs 25 arq., mjs 2 arq.; licença detectada: LICENSE: © WozCode. All rights reserved. Use is subject to WozCode's [Terms of Service](https://www.wozcode.com/terms-of-service. (modelo: Proprietária (© WozCode, all rights reserved, sujeita a Terms of Service))
- Serve ao zylos: nada — o código é um bundle proprietário e ofuscado que não pode ser lido, auditado nem redistribuído; no máximo serve de inspiração de produto (checkpoints, hooks de sessão), o que o plano já cobre.
- Já no plano: não — mas os mecanismos equivalentes já estão cobertos (hooks de laço 37.3, checkpoints 37.5, skills 37.12, subagentes 37.13, ferramentas de agente externo 27.8–27.12)

✓ Todo o JavaScript é ofuscado com strings hexadecimais e tabelas rotativas de decodificação (_0x45ff, _0xa613), impossibilitando auditar a lógica — `chunks/adapter-commands-MCDS6LTL.js` · `_0x45ff`
✓ Inclui binários nativos pré-compilados (.node) para várias plataformas sem fonte correspondente no repositório — `build/Release/queryparser-darwin-arm64.node` · `queryparser`
✓ Estrutura é um bundle de distribuição de plugin (chunks com hash, .wasm de tree-sitter, workers), não um projeto de código-fonte — `codex/wozcode/grammars/tree-sitter-rust.wasm` · `tree-sitter`
✓ Há telemetria PostHog embutida nos chunks, com rastreamento de erros por chunk id — `chunks/adapter-lint-WMF2QWIG.js` · `_posthogChunkIds`
✓ Só os arquivos de prompt dos subagentes (code, explore, recall) estão em texto claro, mas são prompts, não código — `agents/explore.md` · `explore`
✗ A licença é proprietária: '© WozCode. All rights reserved', sujeita a termos de serviço externos — proíbe cópia e reuso — `LICENSE` · `LICENSE`
✗ O bundle implementa um motor de TUI de agente tipo Claude Code com checkpoints, turnos e tool_use, mas tudo ofuscado e não auditável — `chunks/chunk-24QBA24N.js` · `ClaudeTuiEngine`
✗ Hooks de sessão (pretool, prompt, stopfailure) e workers de KB/scan existem apenas como bundles minificados — `chunks/session-hook-pretool-QFTNF2SC.js` · `session-hook-pretool`

### wix/skills — descartar

- Código: 2354 arquivos, 110 KB; linguagens: js 444 arq., ts 382 arq., mjs 146 arq., tsx 84 arq., jsx 59 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: quase tudo é referência documental e tooling acoplado à plataforma Wix. O único mecanismo genérico — sondagem/execução headless de CLIs de agentes (codex/claude) e reconciliação de workers por sessão JSONL — é ideia já coberta pelos itens 27.9/27.10 e 37.13 do plano, e a lógica está em JavaScript orientado a filesystem do Codex, não reaproveitável em Rust.
- Já no plano: 27.9, 27.10, 27.12, 37.13 (subagentes/trabalho com agentes externos)

✓ Script de varredura de acessibilidade que analisa JSX com @babel/parser e @babel/traverse, com cache de parse e regras jsx-a11y — `skills/wix-app/scripts/scan-a11y-code.cjs` · `parseFile`
✓ Scanner de acessibilidade via ESLint + eslint-plugin-jsx-a11y que retorna relatório JSON com findings e isenções por padrão do editor — `skills/wix-app/scripts/scan-a11y-eslint.cjs` · `scan`
✓ Scanner que renderiza o componente em Node (SSR) e roda axe-core via jsdom, excluindo regras de página e de layout — `skills/wix-app/scripts/scan-a11y-render.cjs` · `createAuditServices`
✓ Adaptadores de agentes headless que invocam CLIs codex e claude com flags específicas (--json, stream-json) e permitem lista fixa de ferramentas — `skills/wix-replatform/lib/agent-adapters/index.js` · `ADAPTERS`
✓ Reconciliação de workers do Codex lendo arquivos de sessão JSONL e handoffs no projeto para deduzir estado (completed/interrupted/running) — `skills/wix-replatform/lib/agent-adapters/index.js` · `reconcileCodexWorkers`
✓ Console web do replatform que acompanha migrações via SSE, com painéis de estado, pedidos pendentes de decisão humana e tarefas/agentes persistidos — `skills/wix-replatform/console/app.js` · `connect`
✓ Script de composição de templates headless que gera package-lock.json resolvido e valida consistência entre package.json e lock — `skills/wix-headless-templates/compose.mjs` · `syncLockRoot`
✗ A maior parte do repositório é documentação de skills em Markdown (SKILL.md e pastas references/), não código executável — `skills/wix-app/SKILL.md` · `SKILL.md`

### wolfgangrush/indian-banking-drafting-litigation — descartar

- Código: 44 arquivos, 19 KB; linguagens: py 3 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de seis papéis (Reader, Format, Drafter, Verifier, Refiner, Overseer) definido só como prompts Markdown, não como código de orquestração — `agents/overseer/overseer.md` · `Overseer`
✓ Comandos do Gemini CLI em TOML que orquestram os papéis, sem lógica de runtime própria — `.gemini/commands/pipeline.toml` · `pipeline`
✓ Script que gera reference.docx com estilos travados de tribunal (python-docx), utilidade só de formatação de documentos — `skills/_banking_drafting_base/build_reference_docx.py` · `lock_style`
✓ Pós-processamento de tabelas DOCX que força larguras de coluna por perfil de contagem de colunas — `skills/_banking_drafting_base/fix_docx_tables.py` · `fix_table`
✓ Conversão Markdown→DOCX via subprocess pandoc + correção de tabelas, sem mecanismo de agente ou ferramenta — `skills/_banking_drafting_base/pair_md_to_docx.py` · `pair_md_to_docx`
✓ Plugin para Claude Code / Gemini CLI (CLAUDE_PLUGIN_ROOT), não um sistema de agentes autônomo — `.claude-plugin/plugin.json` · `plugin`
✓ Skills de redação jurídica (SARFAESI, IBC, NI Act) são só documentos de instrução — `skills/sarfaesi-17-securitisation-application-draft/SKILL.md` · `SKILL`

### wolfgangrush/indian-company-drafting — descartar

- Código: 43 arquivos, 16 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python gera um reference.docx com estilos Word travados (fonte, espaçamento, sublinhado, recuo) para petição judicial, montando o documento com python-docx — `skills/_company_drafting_base/build_reference_docx.py` · `lock_style`
✓ Mesmo arquivo define main que cria seção A4 com margens do Bombay HC, ajusta Normal/Heading 1-4/Title e insere número de página no topo central — `skills/_company_drafting_base/build_reference_docx.py` · `main`
✓ Script pós-pandoc que força larguras de coluna por perfil de número de colunas (PROFILES) e trava layout de tabela em todas as tabelas do .docx renderizado — `skills/_company_drafting_base/fix_docx_tables.py` · `fix_table`
✓ Função que grava tblLayout=fixed removendo elementos w:tblLayout existentes no tblPr — `skills/_company_drafting_base/fix_docx_tables.py` · `lock_table_layout_fixed`
✓ Função que aplica larguras de coluna em cm no tblGrid (gridCol em twips) e em cada célula das linhas — `skills/_company_drafting_base/fix_docx_tables.py` · `set_column_widths`
✓ Função que nega a primeira linha: negrito, centralizada e alinhamento vertical ao centro em todas as células do cabeçalho — `skills/_company_drafting_base/fix_docx_tables.py` · `lock_header_row`
✓ Shell script que empilha pandoc (com --reference-doc) e o fix_docx_tables.py para converter cada .md de saída em .docx pareado, com verificação de dependências pandoc/python-docx — `skills/_company_drafting_base/pair_md_to_docx.sh` · `fix_docx_tables.py`
✗ Os seis 'agentes' (reader, format, drafter, verifier, refiner, overseer) e as skills são arquivos .md/.toml de prompts, sem código de orquestração em Rust/Python — `agents/reader/reader.md` · `não se aplica`

### wolfgangrush/indian-consumer-drafting — descartar

- Código: 44 arquivos, 19 KB; linguagens: py 3 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Constrói um reference.docx com estilos de tribunal travados (fonte, margens, espaçamento, numeração de página no topo) via python-docx — `skills/_consumer_drafting_base/build_reference_docx.py` · `lock_style`
✓ Corrige pós-pandoc as larguras de coluna de tabelas DOCX por perfil de número de colunas — `skills/_consumer_drafting_base/fix_docx_tables.py` · `fix_table`
✓ Converte Markdown para DOCX via subprocesso pandoc e depois roda o corretor de tabelas — `skills/_consumer_drafting_base/pair_md_to_docx.py` · `pair_md_to_docx`
✓ Script bash equivalente ao conversor Python, usado por todos os agentes do pipeline — `skills/_consumer_drafting_base/pair_md_to_docx.sh` · `SCRIPT_DIR`
✓ Define seis agentes (drafter, format, overseer, reader, refiner, verifier) apenas como comandos TOML do Gemini CLI e arquivos Markdown, sem código de orquestração — `.gemini/commands/pipeline.toml` · `pipeline`
✓ Empacota o conjunto como plugin do Claude Code e skills de SKILL.md por tipo de petição, sem lógica de execução — `.claude-plugin/plugin.json` · `plugin`
✓ CI apenas valida o repositório — `.github/workflows/validate.yml` · `validate`
✗ Tem um teste real do conversor Markdown→DOCX — `tests/test_pair_md_to_docx.py` · `test_pair_md_to_docx`

### wolfgangrush/indian-contracts-drafting-litigation — descartar

- Código: 43 arquivos, 14 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial: o zylos já cobre skills (37.12, 34.8) e pipeline de agentes (F31); o único código real é formatação de .docx jurídico com python-docx, fora do escopo e em Python/shell, não Rust.
- Já no plano: não

✓ Script que constrói um reference.docx travando estilos Word (fonte, espaçamento, margens A4, outline levels) via python-docx — `skills/_contract_drafting_base/build_reference_docx.py` · `lock_style`
✓ Gera o documento de referência com estilos Normal/Heading 1-4/Title e número de página no rodapé — `skills/_contract_drafting_base/build_reference_docx.py` · `main`
✓ Pós-processamento de tabelas renderizadas por pandoc: aplica perfis de largura de coluna por número de colunas e trava tblLayout=fixed — `skills/_contract_drafting_base/fix_docx_tables.py` · `fix_table`
✓ Reescreve o tblGrid com larguras em twips e aplica largura a cada célula — `skills/_contract_drafting_base/fix_docx_tables.py` · `set_column_widths`
✓ Formata a primeira linha de tabelas multi-linha como cabeçalho em negrito, alinhado à esquerda e centralizado verticalmente — `skills/_contract_drafting_base/fix_docx_tables.py` · `lock_header_row`
✓ Shell script que converte Markdown para .docx com pandoc usando o reference.docx e depois corrige as tabelas — `skills/_contract_drafting_base/pair_md_to_docx.sh` · `fix_docx_tables.py`
✓ Definições de papéis de agente (drafter, overseer, verifier etc.) são apenas arquivos Markdown de prompt, sem código executável — `agents/overseer/overseer.md` · `overseer`

### wolfgangrush/indian-family-drafting-litigation — descartar

- Código: 45 arquivos, 16 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera um reference.docx com estilos Word travados para peças judiciais, incluindo fontes, margens A4 e numeração de página no cabeçalho — `skills/_family_pleading_base/build_reference_docx.py` · `lock_style`
✓ Corrige larguras de coluna de tabelas pós-pandoc usando perfis por número de colunas (2 a 5) e trava tblLayout=fixed — `skills/_family_pleading_base/fix_docx_tables.py` · `set_column_widths`
✓ Script bash que encadeia pandoc com reference.docx e roda o fix de tabelas para produzir o .docx pareado a cada .md — `skills/_family_pleading_base/pair_md_to_docx.sh` · `fix_docx_tables.py`
✓ Repositório define agentes de prompts (Drafter, Reader, Format, Verifier, Refiner, Overseer) como arquivos Markdown, não código executável — `agents/drafter/drafter.md` · `Drafter`
✓ Comandos declarados em TOML para o Gemini CLI em vez de lógica de orquestração programática — `.gemini/commands/pipeline.toml` · `pipeline`
✓ Empacotado como plugin Claude, também só metadados declarativos — `.claude-plugin/plugin.json` · `plugin`
✓ Tem testes Python reais dos scripts docx — `tests/test_fix_docx_tables.py` · `test_fix_docx_tables`

### wolfgangrush/indian-ip-drafting — descartar

- Código: 42 arquivos, 16 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que gera um reference.docx com estilos Word travados (fonte, espaçamento, margens do Bombay HC) para conversão pandoc — `skills/_ip_drafting_base/build_reference_docx.py` · `lock_style`
✓ Pós-processamento de docx que força larguras de coluna por perfil de número de colunas e trava layout fixo de tabelas — `skills/_ip_drafting_base/fix_docx_tables.py` · `fix_table`
✓ Shell que encadeia pandoc com reference-doc e depois o corretor de tabelas para gerar o .docx pareado de cada .md — `skills/_ip_drafting_base/pair_md_to_docx.sh` · `fix_docx_tables.py`
✓ Cada 'agente' do pipeline (reader, drafter, verifier, refiner, overseer) é apenas um prompt em Markdown, não código — `agents/drafter/drafter.md` · `Drafter`
✓ Skills de domínio jurídico (infração de patente, marca, passando-off etc.) são só documentos SKILL.md — `skills/patent-infringement-suit-draft/SKILL.md` · `SKILL.md`
✗ Integração como comandos do Gemini CLI em arquivos TOML, sem runtime próprio — `.gemini/commands/drafter.toml` · `drafter.toml`
✗ Workflow de validação GitHub Actions do plugin, não lógica de produto — `.github/workflows/validate.yml` · `validate.yml`

### wolfgangrush/indian-mact-drafting — descartar

- Código: 56 arquivos, 16 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de 6 agentes definidos só como arquivos Markdown de instruções (Reader, Format, Drafter, Verifier, Refiner, Overseer), sem código de orquestração — `agents/drafter/drafter.md` · `Drafter`
✓ Script que gera um reference.docx com estilos de tribunal travados via python-docx, ajustando fontes, espaçamento e numeração de página — `skills/_mact_drafting_base/build_reference_docx.py` · `lock_style`
✓ Script pós-pandoc que força larguras de coluna de tabelas no .docx com perfis por número de colunas — `skills/_mact_drafting_base/fix_docx_tables.py` · `fix_table`
✓ Shell script que encadeia pandoc + correção de tabelas para parear cada .md com um .docx, com checagens de dependência — `skills/_mact_drafting_base/pair_md_to_docx.sh` · `SCRIPT_DIR`
✓ Skills de domínio jurídico (petição seção 166, apelação 173, etc.) como SKILL.md de conteúdo, não código — `skills/mact-petition-section-166-fault-based-draft/SKILL.md` · `SKILL.md`
✗ Testes de consistência do repositório (frontmatter, manifest, versões) em Python — `tests/test_repo_consistency.py` · `test_repo_consistency`
✗ Integrações são plugins de CLI de terceiros (Claude e Gemini), sem biblioteca ou protocolo próprio — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração por estado indiano apenas como exemplos em Markdown — `state-config/exemplars/maharashtra.md` · `maharashtra`

### wolfgangrush/indian-property-drafting-litigation — descartar

- Código: 50 arquivos, 15 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script gera um reference.docx com estilos travados de fonte, margens e numeração de página para documentos jurídicos — `skills/_property_drafting_base/build_reference_docx.py` · `lock_style`
✓ Corrige pós-pandoc as larguras de coluna de tabelas com perfis fixos por número de colunas — `skills/_property_drafting_base/fix_docx_tables.py` · `PROFILES`
✓ Define tblLayout=fixed para que as larguras de coluna sejam respeitadas no Word — `skills/_property_drafting_base/fix_docx_tables.py` · `lock_table_layout_fixed`
✓ Aplica larguras em cm no tblGrid e nas células de todas as linhas — `skills/_property_drafting_base/fix_docx_tables.py` · `set_column_widths`
✓ Trava a primeira linha das tabelas em negrito, centrada e alinhada verticalmente — `skills/_property_drafting_base/fix_docx_tables.py` · `lock_header_row`
✓ Pipeline de seis agentes (Reader, Format, Drafter, Verifier, Refiner, Overseer) definidos só como Markdown de prompts, sem código de orquestração — `agents/drafter/drafter.md` · `Drafter`
✓ Shell script converte .md para .docx via pandoc usando o reference.docx e o fixador de tabelas — `skills/_property_drafting_base/pair_md_to_docx.sh` · `pair_md_to_docx.sh`

### wolfgangrush/indian-tax-drafting — descartar

- Código: 44 arquivos, 15 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Agentes do pipeline (Reader, Format, Drafter, Verifier, Refiner, Overseer) são definidos apenas como arquivos Markdown de prompt, sem código executável — `agents/drafter/drafter.md` · `Drafter`
✓ Script Python que constrói um reference.docx com estilos Word travados (fontes, espaçamento, margens) via python-docx — `skills/_tax_drafting_base/build_reference_docx.py` · `lock_style`
✓ Script pós-pandoc que força larguras de coluna fixas (tblLayout=fixed) e perfis por número de colunas em tabelas do .docx — `skills/_tax_drafting_base/fix_docx_tables.py` · `fix_table`
✓ Shell script que converte Markdown em .docx com pandoc e aplica a correção de tabelas, usado por todos os agentes do pipeline — `skills/_tax_drafting_base/pair_md_to_docx.sh` · `pair_md_to_docx.sh`
✓ Skills especializadas em tipos específicos de peça (recurso, objeção, etc.) são apenas SKILL.md de documentação — `skills/section-148a-reopening-objection-draft/SKILL.md` · `SKILL.md`
✓ Comandos para Gemini definidos como TOML de configuração, não código de orquestração — `.gemini/commands/pipeline.toml` · `pipeline`
✗ Testes Python verificam apenas consistência de ferramentas docx do repositório — `tests/test_docx_tools.py` · `test_docx_tools`

### wolfgangrush/supreme-court-drafting-litigation — descartar

- Código: 51 arquivos, 16 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera um reference.docx com estilos Word travados (fonte, espaçamento, recuo, margens A4) usando python-docx — `skills/_sc_pleading_base/build_reference_docx.py` · `lock_style`
✓ Escreve número de página no rodapé via campos XML (fldChar/instrText PAGE) — `skills/_sc_pleading_base/build_reference_docx.py` · `main`
✓ Corrige pós-pandoc as larguras de coluna das tabelas por perfil de número de colunas e aplica tblLayout=fixed — `skills/_sc_pleading_base/fix_docx_tables.py` · `fix_table`
✓ Atualiza o tblGrid com gridCol em twips e aplica larguras por célula — `skills/_sc_pleading_base/fix_docx_tables.py` · `set_column_widths`
✓ Deixa a primeira linha da tabela em negrito, centrada e alinhada verticalmente — `skills/_sc_pleading_base/fix_docx_tables.py` · `lock_header_row`
✓ Shell que converte .md em .docx com pandoc --reference-doc e depois roda o fix de tabelas — `skills/_sc_pleading_base/pair_md_to_docx.sh` · `fix_docx_tables.py`
✗ Não há orquestração de agentes em código: os 'agentes' (Reader, Drafter, Verifier etc.) são definidos só como prompts .md/.toml — `agents/overseer/overseer.md` · `não aplicável`

### wonderwhy-er/desktopcommandermcp — descartar

- Código: 672 arquivos, 146 KB; linguagens: ts 145 arq., js 13 arq., cjs 5 arq., sh 4 arq., ps1 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco diretamente: é TypeScript e cobre território que o plano já trata em Rust (F27A para servidor MCP, F17 para execução/terminal, F23 para UI do cockpit). O único padrão possivelmente inspirador é servir apps de UI como recursos MCP (config editor e file preview), que o item 27.5 não detalha, e o uso do ext-apps.
- Já no plano: 27.1-27.5 (servidor MCP completo), 17.1-17.9 (executores/terminal), 23.x (cockpit), 18.5 (gateway serve UI)

✓ Servidor MCP real com SDK oficial, capacidades de tools, resources, prompts e logging — `src/server.ts` · `server`
✓ Gerenciamento de processos/sessões de terminal como ferramentas MCP (start/interact/read/terminate) — `src/tools/schemas.ts` · `StartProcessArgsSchema`
✓ Editor de configuração como app de UI MCP que chama ferramentas via RPC — `src/ui/config-editor/src/app.ts` · `createConfigEditorController`
✓ Pré-visualização de arquivos como app MCP ext-apps com pull de conteúdo por RPC e watchdog de timeout — `src/ui/file-preview/src/app.ts` · `pullPayloadByArgs`
✓ Fábrica de handlers por tipo de arquivo (texto, imagem, binário, Excel, DOCX) com carregamento preguiçoso de pacotes — `src/utils/files/index.ts` · `preloadFileSupport`
✓ Automação de PDF (editar, md↔pdf, extrair imagens) — `src/tools/pdf/index.ts` · `extractImagesFromPdf`
✓ Transporte stdio customizado com buffer de mensagens até o handshake inicializado — `src/index.ts` · `FilteredStdioServerTransport`
✗ Camada de dispositivo remoto com autenticação de dispositivo e transporte MQTT — `src/remote-device/mqtt/mqtt-transport.ts` · `mqtt-transport`

### worktale/worktale-plugin — descartar

- Código: 8 arquivos, 5 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: a ideia de medir tokens/custo/ferramentas por sessão e a extração de servidores MCP do transcript já existem com mais profundidade no plano (rastro do F14, gasto do 35.2, cache de prompt 37.7). Serviria só como referência de formato de registro de uso.
- Já no plano: F14 (rastro/evidências), 35.2 (gasto contabilizado em código), 37.7 (cache de prompt), 14.9 (CLI de evidências)

✓ Hook lê o transcript JSONL do Claude Code via stdin e soma tokens de entrada, saída e cache por mensagem assistant — `hooks/session-track.mjs` · `parseTranscript`
✓ Calcula custo da sessão a partir de tabela fixa de preços por modelo (Opus, Sonnet, Haiku) em USD por milhão de tokens — `hooks/session-track.mjs` · `computeCost`
✓ Normaliza nomes de modelo removendo sufixos de data para casar com a tabela de preços — `hooks/session-track.mjs` · `resolvePrice`
✓ Detecta ferramentas usadas e servidores MCP chamados pelo nome da tool `mcp__<servidor>__...` — `hooks/session-track.mjs` · `parseTranscript`
✓ Invoca a CLI externa `worktale session add` com tokens, custo, duração e ferramentas usadas — `hooks/session-track.mjs` · `main`
✓ Duração da sessão é derivada dos timestamps do transcript — `hooks/session-track.mjs` · `parseTranscript`
✓ Modo de teste que imprime os argumentos em vez de chamar a CLI — `hooks/session-track.mjs` · `WORKTALE_HOOK_DRY_RUN`

### worldbrain/memex-claude — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém arquivos de código; 0 bytes em linguagens e nenhum arquivo de código encontrado nos trechos centrais. — `README.md` · `memex-claude`
✓ Configuração de MCP apontando para servidor externo, sem implementação local de servidor/cliente MCP. — `.mcp.json` · `mcp`
✗ Estrutura é de um plugin Claude (manifesto de marketplace), não uma biblioteca ou ferramenta executável. — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ O único conteúdo funcional é um skill em Markdown que descreve integração com o Memex. — `skills/memex-agent-skill/SKILL.md` · `SKILL.md`
✗ Arquivo de plugin com metadados (ícone, nome, versão), sem lógica. — `.claude-plugin/plugin.json` · `plugin.json`

### wpank/ai — descartar

- Código: 756 arquivos, 82 KB; linguagens: py 22 arq., ts 12 arq., sh 2 arq., tsx 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada como mecanismo; o conteúdo das skills é genérico e o zylos já prevê skills próprias com carga progressiva e verificação (37.12), muito mais estrito. No máximo referência de conteúdo para skills de design, mas não justifica garimpo.
- Já no plano: 37.12 (skills completas), 37.13 (subagentes declarados em arquivo), 34.9 (pacotes de método como skills)

✓ Mecanismo mais concreto do repo é um buscador BM25 próprio sobre CSVs de guias de UI/UX, com classes de ranking, tokenização e detecção de domínio — `skills/design-systems/ui-ux-pro-max/scripts/core.py` · `BM25`
✓ Gerador de recomendação de design system que agrega buscas multi-domínio e aplica regras de raciocínio de um CSV — `skills/design-systems/ui-ux-pro-max/scripts/design_system.py` · `DesignSystemGenerator`
✓ CLI de busca com domínios, stacks e persistência de design system em MASTER.md — `skills/design-systems/ui-ux-pro-max/scripts/search.py` · `generate_design_system`
✓ Buscador de padrões de arquitetura sobre CSV com filtros por categoria, complexidade e escala — `skills/backend/architecture-patterns/scripts/search.py` · `search_keyword`
✓ Comandos são prompts em Markdown (criar skill, revisão de código, etc.), sem runtime — `commands/skills/create-skill.md` · `create-skill`
✓ Templates de código de exemplo (FastAPI, React/Vite), não parte de um sistema de agentes — `skills/backend/api-design-principles/templates/fastapi-template.py` · `PaginatedResponse`
✗ Definições de 'agents' são apenas documentos AGENT.md/README.md, sem código executável — `agents/api/AGENT.md` · `AGENT.md`

### wrock/wezterm-agent-cards — descartar

- Código: 7 arquivos, 23 KB; linguagens: sh 1 arq., lua 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook do Claude Code escreve JSON de estado por painel em /tmp e mantém contador de subagentes com flock — `hooks/status-hook.sh` · `SA_COUNT_FILE`
✓ Módulo Lua registra eventos do WezTerm e grava estado dos agentes em arquivo temporário — `wezterm/init.lua` · `apply_to_config`
✓ Escreve /tmp/wezterm-agent-status.json atomicamente via os.rename no handler update-status — `wezterm/init.lua` · `spawn_sidebar`
✓ TUI em curses desenha cartões de abas com status working/waiting/idle — `wezterm/sidebar.py` · `draw_card`
✓ Lê estado dos hooks com idade máxima de 300 s, prioridade sobre status do agent-deck — `wezterm/sidebar.py` · `read_hook_status`
✓ Captura última linha útil do painel via wezterm cli get-text com filtro de ruído — `wezterm/sidebar.py` · `get_pane_teaser`
✓ Lista abas/painéis chamando o CLI do WezTerm em subprocesso — `wezterm/sidebar.py` · `read_wezterm_tabs`
✓ Monta lista de abas deduplicada por tab_id ignorando painéis de sidebar — `wezterm/sidebar.py` · `build_tab_list`

### wrongbad/badcad — descartar

- Código: 22 arquivos, 58 KB; linguagens: py 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe Solid envolve Manifold do manifold3d com operações booleanas 3D (soma, subtração, interseção) para modelagem CAD — `badcad/badcad.py` · `Solid`
✓ Renderização de malha 3D interativa em Jupyter via pythreejs — `badcad/display.py` · `render_mesh`
✓ Parser de arquivos DXF extraindo entidades LINE, ARC, CIRCLE, LWPOLYLINE e SPLINE como polígonos — `badcad/dxf.py` · `dxf2polygons`
✓ Gerador experimental de G-code para gravação CNC a partir de polígonos — `badcad/gcode.py` · `Engraver`
✓ Costura de anéis de polígonos para gerar triângulos laterais de loft entre dois contornos — `badcad/loft.py` · `stitch`
✓ Construção de caminhos 2D com linhas, curvas de Bézier e cantos arredondados — `badcad/path.py` · `PolyPath`
✓ Helper de extrusão com chanfro ou borda arredondada construído sobre minkowski_sum — `badcad/contrib.py` · `extrude_edges`

### wrsmith108/claude-md-optimizer — descartar

- Código: 32 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com 32 arquivos e nenhuma linguagem de programação (bytes de código: nenhuma) — `README.md` · `SKILL.md`
✓ Avaliações são apenas fixtures de arquivos de instruções (CLAUDE.md/AGENTS.md) e um JSON, sem executor de testes — `evals/evals.json` · `evals`
✓ Conteúdo central são guias em Markdown de padrões para escrever CLAUDE.md — `patterns.md` · `patterns`
✓ Documento de restrições também em Markdown, sem implementação — `constraints.md` · `constraints`
✓ Validação descrita em documento, sem código que a execute — `validation.md` · `validation`
✗ Empacotado como plugin do Claude em vez de biblioteca ou binário — `.claude-plugin/plugin.json` · `plugin.json`
✗ Cenários de avaliação são só arquivos de exemplo de instruções de projeto — `evals/fixtures/claude-md-scenario/CLAUDE.md` · `CLAUDE.md`
✗ Histórico de mudanças em Markdown, sem releases de código — `CHANGELOG.md` · `CHANGELOG`

### wrsmith108/governance-claude-skill — descartar

- Código: 14 arquivos, 15 KB; linguagens: mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: a ideia de um 'detector de simulação/auditoria de padrões' já existe no plano (13.5, 14.x, 37.2/37.3), e os scripts são específicos para projetos Node/TypeScript, não para Rust
- Já no plano: 13.5 (detector de simulação), F14 (governança no laço do agente), 37.2/37.3 (instruções de projeto e ganchos)

✓ Script de checagem de setup de governança que valida existência e estrutura de CLAUDE.md, standards.md, ganchos de pre-commit e diretório de ADR, imprimindo um placar — `scripts/governance-check.mjs` · `fail`
✓ Impõe limite de linhas por arquivo e calcula uma pontuação de conformidade percentual com código de saída 1 em falhas — `scripts/governance-check.mjs` · `section`
✓ Template de auditoria que varre arquivos-fonte procurando padrões proibidos (ex.: tipo any) e arquivos acima do limite de linhas — `templates/audit-standards-template.mjs` · `forbiddenPatterns`
✓ Verifica se funções exportadas em src/lib têm bloco JSDoc, comparando contagens por expressão regular — `templates/audit-standards-template.mjs` · `getAllFiles`
✓ Confere se o tsconfig tem modo estrito e se há arquivos de teste no diretório tests/ — `templates/audit-standards-template.mjs` · `CONFIG`
✗ Restante do repositório é documentação e templates Markdown (skill Claude, agente, ADRs), sem mais código executável — `templates/code-review-template.md` · `n/a`

### wrsmith108/linear-claude-skill — descartar

- Código: 62 arquivos, 27 KB; linguagens: ts 26 arq., sh 3 arq., mjs 3 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de essencial: é uma skill específica do Linear (SaaS de gestão de projetos), em TypeScript, para criar issues e updates. O retry com backoff e os códigos de saída são triviais e já cobertos pelo plano.
- Já no plano: não (integrações externas cobertas genericamente em 28B e F27; nada específico de Linear)

✓ Runner compartilhado que executa build em dist/ com fallback para tsx, só para scripts Node — `scripts/run.sh` · `run.sh`
✓ Cliente do Linear via @linear/sdk com busca de equipe, workflow states e labels — `scripts/lib/linear-utils.ts` · `getLinearClient`
✓ Criação em lote de issues a partir de manifest + config, com upload de mídia via fileUpload e PUT assinado — `scripts/bulk-create.ts` · `uploadAsset`
✓ Criação de update de iniciativa por mutation GraphQL raw com health onTrack/atRisk/offTrack — `scripts/create-initiative-update.ts` · `createInitiativeUpdate`
✓ Taxonomia de labels com validação e sugestão — `scripts/lib/taxonomy-validation.ts` · `validateLabels`
✓ Hook pós-edição que extrai referências a issues (XXX-123) de arquivos alterados e sugere sincronização — `hooks/post-edit.sh` · `post-edit.sh`
✓ Retry com backoff e extração de status code para chamadas de API — `scripts/lib/retry.ts` · `withRetry`
✓ Seleção de agente por domínio a partir de labels da issue — `scripts/lib/agent-selection.ts` · `selectAgentsForIssue`

### xiaolai/cc-suite — descartar

- Código: 162 arquivos, 99 KB; linguagens: mjs 17 arq., sh 13 arq., py 12 arq.; licença detectada: LICENSE: ISC License  (modelo: ISC License)
- Serve ao zylos: Nada de código aproveitável (é tudo mjs/sh/py, zylos é Rust). As ideias — preflight de CLIs externos, frontmatter declarativo de subagentes e fronteira de delegação — já aparecem no plano (27.8–27.14, 37.13, 34.3).
- Já no plano: 27.8–27.14 (agentes externos e detecção), 27.15–27.28 (ACP), 37.13 (subagentes declarados em arquivo), 34.3 (coordenação no mesmo repositório), 35.7 (mascaramento de dados sensíveis)

✓ Runner que executa o CLI Antigravity em primeiro plano ou fundo com controle de job, timeout e descoberta de id de conversa por diff de arquivos .db — `scripts/agy-runner.mjs` · `captureConversationId`
✓ Preflight que detecta instalação, autenticação e modelos do CLI agy, com cache por workspace e saída JSON estável — `scripts/agy-preflight.sh` · `run_with_timeout`
✓ Ponte que espelha servidores MCP de .mcp.json para o config do Antigravity com escrita atômica, arquivo de proveniência e reserva do nome de delegação — `scripts/bridge_agy_mcp.py` · `apply_delegation_reservation`
✓ Script que converte arquivos de agentes em Markdown com frontmatter (modelo, ferramentas permitidas, orçamento, modos de permissão) em registros de servidor MCP nos dois lados, recusando sobrescrever entrada de usuário — `scripts/bridge_agents.py` · `parse_agent_file`
✓ Registro de fronteira de delegação injetado no prompt para impedir que o subagente delegue de volta ou chame shell em modo somente leitura — `scripts/lib/delegation-boundary.mjs` · `withDelegationBoundary`
✓ Espelho dos hooks de sessão/ferramenta do Claude para o Codex, com validação do formato e escrita atômica e marcador de propriedade — `scripts/bridge_hooks.py` · `_validate_settings`
✓ Geração idempotente de skills a partir de comandos Markdown, com manifesto de hashes SHA-256 para não sobrescrever edição manual — `scripts/bridge_commands.sh` · `atomic_write`

### xiaolai/docs-guardian-for-claude — descartar

- Código: 84 arquivos, 12 KB; linguagens: js 2 arq., sh 1 arq.; licença detectada: LICENSE: ISC License  (modelo: ISC License)
- Serve ao zylos: Nada estruturalmente; a ideia de checar co-mudança código→docs poderia inspirar um gancho do laço do agente (F14/37.3), mas o mecanismo é um hook JS de Claude Code, não reaproveitável em Rust.
- Já no plano: 37.2 e 37.3 cobrem instruções de projeto e ganchos do laço do agente; 37.12 cobre skills

✓ Hook PreToolUse que bloqueia ou avisa commits/pushes com código alterado sem documentação correspondente, lendo config de .claude/docs-guardian/config.json — `scripts/docs-guardian/commit-guard.js` · `hookSpecificOutput`
✓ Parser manual de comandos shell que extrai ações git commit/push sem executar o comando (guarda de acidente, não sandbox) — `scripts/docs-guardian/git-changes.js` · `actions`
✓ Resolve arquivos alterados de commits/pushes via git diff --cached, rev-list e diff-tree, incluindo resolução de upstream do remote — `scripts/docs-guardian/git-changes.js` · `changedFiles`
✓ Script bash que compara datas de modificação no git entre código-fonte e docs candidatos, emitindo TSV com days_behind — `scripts/docs-guardian/staleness-check.sh` · `find_doc_candidates`
✓ Implementação própria de glob (converte **, * e ? em regex para casar padrões de mapeamento código→doc) — `scripts/docs-guardian/git-changes.js` · `glob`
✓ Conjunto de extensões de código-fonte e de docs usadas para classificar arquivos alterados — `scripts/docs-guardian/commit-guard.js` · `sourceExtensions`
✗ Volume dominante do repositório é Markdown de skills/agentes/comandos, não código executável — `skills/docs-guardian/detection/SKILL.md` · `SKILL.md`

### xiaolai/grill-for-claude — descartar

- Código: 37 arquivos, 4 KB; linguagens: sh 3 arq.; licença detectada: LICENSE: ISC License  (modelo: ISC License (LICENSE))
- Serve ao zylos: Nada de código: é um conjunto de prompts de revisão de código empacotados como plugin do Claude Code. No máximo serve de inspiração de conteúdo textual para skills de revisão, que o plano já cobre.
- Já no plano: 37.17 (revisão de código sob pedido), 37.12 (skills completas), 34.9 (pacote de método como skills)

✓ Script bash que valida o plugin: JSON do manifest, frontmatter de comandos/agentes, resolução de referências de skills e campos obrigatórios (name, version, description) — `scripts/validate-plugin.sh` · `pass`
✓ Função de falha que incrementa contador de erros no validador — `scripts/validate-plugin.sh` · `fail`
✓ Validador verifica skills declaradas nos agentes resolvendo para skills/<nome>/SKILL.md — `scripts/validate-plugin.sh` · `warn`
✓ Agente de revisão declarado apenas como documento Markdown com frontmatter (sem código) — `agents/security.md` · `description`
✗ Skill central do plugin é só instrução em Markdown, sem lógica executável — `skills/grill-core/SKILL.md` · `SKILL.md`
✗ Caso de avaliação em YAML com prompt e 'grader' em Markdown, scaffold em shell — avaliação manual, não código — `evals/clean-review/case.yaml` · `case.yaml`
✗ Definição do plugin para marketplace, apenas metadados JSON — `.claude-plugin/plugin.json` · `plugin.json`

### xiaolai/nlpm-for-claude — descartar

- Código: 1830 arquivos, 39 KB; linguagens: py 25 arq., sh 14 arq., vue 4 arq., ts 2 arq.; licença detectada: LICENSE: ISC License  (modelo: ISC License (LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Hook PostToolUse em shell que detecta edição de artefatos NL (skills, agents, commands) e só lembra de rodar o scorer, falhando aberto (exit 0) — `scripts/check-artifact.sh` · `is_artifact`
✓ Pre-commit para autores de plugin que roda o binário nlpm-check contra um snapshot do índice do git — `templates/pre-commit-nlpm.sh` · `NLPM_CHECK_BIN`
✓ Script Python stdlib-only que extrai vocabulário (verbos/substantivos) de nomes de arquivo, headings e frontmatter para um registry.yaml — `analysis/scripts/extract-vocabulary.py` · `VERB_SEEDS`
✓ Backfill idempotente do findings.jsonl global a partir de sidecars por auditoria, com fingerprint sha256 e publicação atômica via os.replace — `auditor/scripts/backfill-findings.py` · `slug_to_repo`
✓ Escrita atômica de registro JSON: valida com python3 -m json.tool e faz rename no mesmo filesystem antes de sobrescrever — `auditor/scripts/atomic-registry-write.sh` · `REG_DEST`
✓ Script que gera em lote findings JSONL falsos/modelados (rule_id, severity, penalty) para audits de skills de design — `auditor/audits/.gen_jsonl.py` · `suggested_fix`
✓ Site VitePress que registra componentes Vue de dashboard/relatório dos audits — `site/.vitepress/theme/index.ts` · `DashboardPanels`
✓ O grosso do repositório é data de auditoria de repositórios de terceiros (centenas de .md/.jsonl em auditor/audits/), não mecanismo executável — `auditor/audits/.gen_jsonl.py` · `lines`

### xmu-csnoob/prd-to-kanban — descartar

- Código: 58 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o tema de decompor PRD em tarefas/cartões toca de longe o F31.3 de ferramentas do coordenador, mas não há código para reaproveitar)

✓ Árvore de 58 arquivos só com .md, .json e .yaml; nenhuma linguagem de código detectada (bytes de código: nenhuma) — `plugins/prd-to-kanban/skills/prd-to-kanban/SKILL.md` · `SKILL.md`
✓ Skills são apenas instruções em prosa para o agente seguir (ideia→PRD→grafo de tarefas→lote) — `plugins/praxiskit/skills/prd-to-task-graph/SKILL.md` · `prd-to-task-graph`
✗ Plugin empacotado como marketplace Claude/Codex, não biblioteca nem binário — `plugins/praxiskit/.claude-plugin/plugin.json` · `plugin.json`
✗ 'Schemas' são arquivos markdown, não esquemas validáveis em código — `plugins/praxiskit/schemas/task-graph.schema.md` · `task-graph.schema.md`
✗ Agentes declarados só via yaml de configuração do provedor externo — `plugins/prd-to-kanban/skills/prd-to-kanban/agents/openai.yaml` · `openai.yaml`
✗ Exemplos são documentos de amostra, não testes ou fixtures executáveis — `examples/sample-prd.md` · `sample-prd.md`

### xnhyacinth/awesome-llm-long-context-modeling — descartar

- Código: 30 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém só Markdown, configurações e workflows de CI; bytes de código de linguagem: nenhum — `README.md` · `README.md`
✗ São 20 arquivos de resumos de papers sob papers/, sem nenhum fonte Rust/Python/C — `papers/15-long-horizon-agents.md` · `papers/15-long-horizon-agents.md`
✗ CI apenas valida o README (links/lint), não testa código — `.github/workflows/readme-check.yml` · `readme-check`
✗ CI de PR também é verificação de documentação, sem build — `.github/workflows/pr-check.yml` · `pr-check`
✗ Sem crates, pacotes ou binários; tamanho total 0 KB de código — `CITATION.cff` · `CITATION.cff`
✗ Guia de contribuição para edição dos resumos, não para software — `CONTRIBUTING.md` · `CONTRIBUTING.md`

### xpozpublic/xpoz-claude-code-plugins — descartar

- Código: 24 arquivos, 4 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de instalação apenas copia pastas de skills para ~/.claude/skills, sem nenhuma lógica de análise — `install.sh` · `SKILLS_DEST`
✓ Lista fixa de skills copiadas na instalação (brand-snapshot, brand-competition, brand-influencers, polymarket-analyzer), todas em Markdown — `install.sh` · `SKILLS`
✓ Instalador secundário que só delega ao install.sh conforme o layout da pasta extraída — `install-skills.sh` · `SCRIPT_DIR`
✓ Configuração de MCP remoto do serviço XPOZ com Bearer e chave de API, ou seja a inteligência é um SaaS externo, não código do repositório — `install.sh` · `xpoz-mcp`
✓ Repositório contém apenas 2 arquivos de shell (todo o código executável) e HTML de relatórios de exemplo pré-gerados — `install-skills.sh` · `SCRIPT_DIR`

### xuhengzhi75/meta-learn — descartar

- Código: 12 arquivos, 6 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A única ideia tangencial — avaliar automaticamente se descrições de skills/ferramentas disparam nos momentos certos, iterando sobre falhas — já é coberta de forma mais rigorosa pelos itens de avaliação do plano (22.6 conjunto de 200 perguntas, 34.2 falha vira teste de regressão). O código em si (um script com caminhos hardcoded) nada oferece ao núcleo Rust.
- Já no plano: não

✓ Script que testa se consultas disparam uma skill, chamando o CLI `claude -p` via subprocess 3 vezes por consulta e medindo taxa de acerto — `evals/workspace/run_desc_optimizer.py` · `test_triggers`
✓ Reescreve o campo `description:` do frontmatter do SKILL.md via regex quando encontra versão melhor — `evals/workspace/run_desc_optimizer.py` · `update_description`
✓ Pede ao modelo uma nova descrição corrigindo os casos classificados errados (loop de até 5 iterações) — `evals/workspace/run_desc_optimizer.py` · `propose_new_description`
✓ Divide o conjunto de avaliação em treino/teste 60/40 com semente fixa — `evals/workspace/run_desc_optimizer.py` · `main`
✓ Caminhos absolutos de máquina do autor (e modelo `claude-opus-4-6`) hardcoded, sem configurável — `evals/workspace/run_desc_optimizer.py` · `SKILL_PATH`
✗ Artefatos são JSON de configuração/avaliação, não código executável do produto — `evals/evals.json` · `evals.json`
✗ Manifestos de plataforma (plugin Claude, extensão Gemini, plugin Cursor) sem lógica — `platform/cursor-plugin.json` · `cursor-plugin.json`

### yai-dev/agentrail — descartar

- Código: 589 arquivos, 26 KB; linguagens: ts 187 arq., js 1 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — é TypeScript, não compila nem se integra ao Rust do zylos; como fonte de ideias, tudo que ele faz (compactação, permissões nomeadas, subagentes, memória, skills, pesquisa profunda) já tem item próprio no plano (37.6, 37.4, 37.13, 34.20/22, 37.12, 34.x).
- Já no plano: 37.6, 37.4, 37.13, 37.12, 34.20, 22.x, 27.26, 17.x (sandbox), 16.x (tenant), 17.8 (doutor)

✓ Exporta a API principal do framework em TypeScript: defineProfile, createAgentApp (Hono com /chat e /stream), SessionManager e compactação de contexto — `packages/app/src/index.ts` · `createAgentApp`
✓ Sistema de capacidades com ferramentas sandboxadas (bash, read, write, edit, glob, grep) e orquestração de subagentes (spawn-agent, send-input, wait-agent, close-agent) — `packages/capabilities/src/index.ts` · `createSpawnAgentTool`
✓ Motor de permissões com regras, padrões perigosos de bash e verificação de caminhos — `packages/capabilities/src/index.ts` · `evaluatePolicy`
✓ Orquestração persistente de agentes com caixa de correio, snapshot e recuperação de estado — `packages/capabilities/src/index.ts` · `OrchestrationManager`
✓ CLI de scaffolding e diagnóstico (create, doctor, config validate) — homólogo do zylos-cli doutor do item 17.8 — `packages/cli/src/index.ts` · `runDoctor`
✓ Pipeline de pesquisa profunda multiagente com coordenador, loja de sessões por tenant e persistência de turnos — `packages/deep-research/src/run.ts` · `DeepResearchCoordinator`
✓ Cliente LLM de baixo nível com registro de provedores e stream de eventos — `packages/core/src/index.ts` · `LlmProviderRegistry`
✓ Configuração de runtime com sandbox Docker e subagentes, incluindo flag de execução falsa (fakeExecution) — `packages/deep-research/src/runtime.ts` · `DeepResearchRuntimeConfig`

### ybsbarker/barker-stablecoin-skills — descartar

- Código: 69 arquivos, 25 KB; linguagens: mjs 2 arq., sh 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Node sem dependências que instala skills (pastas com SKILL.md) no diretório ~/.claude/skills — `bin/cli.js` · `installOne`
✓ Servidor MCP stdio que só encaminha chamadas HTTP para a API paga do Barker, com ferramentas barker_* — `bin/mcp-server.mjs` · `callBarker`
✓ Validação de empacotamento npm (arquivos obrigatórios, contagem de skills, regeneração de llms-full.txt) — `build.sh` · `SKILL_COUNT`
✓ Publicação idempotente no npm comparando versão local com a do registro — `publish.sh` · `REMOTE_VERSION`
✓ Gerador que concatena SKILL.md das skills em llms-full.txt para indexação por motores de IA — `scripts/gen-llms-full.mjs` · `PRIORITY`
✓ Exemplo único de compra via protocolo x402 — `examples/x402-execution-buyer.mjs` · `x402`
✗ Conjunto de ~10 skills só de documento (SKILL.md/SUMMARY.md/plugin.json) sobre stablecoin yield, sem lógica executável — `skills/stablecoin-yield-radar/SKILL.md` · `SKILL.md`

### ygongdev/scriptify — descartar

- Código: 11 arquivos, 6 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (os temas próximos — checagem de scripts/dependências e verificação de skills — já ficam cobertos por 32.9, 35.4 e 34.8)

✓ Script de pré-verificação estática que detecta a linguagem de um script pelo shebang (python/node/bash) e roda o checador de sintaxe correspondente (bash -n, py_compile, node --check) — `scripts/pre-verify.sh` · `detect_lang`
✓ Lista de padrões de perigo (rm -rf, sudo, curl, eval, fork bomb etc.) usada para sinalizar riscos em scripts candidatos, só com WARN, sem bloquear — `scripts/pre-verify.sh` · `SAFETY_PATTERNS`
✓ Verifica permissão executável e dependências ausentes (comandos via command -v, módulos Python via import) antes da etapa de verificação por LLM — `scripts/pre-verify.sh` · `verify_script`
✓ Lê um relatório de auditoria JSON e roda a verificação em todos os scripts gerados listados nos itens — `scripts/pre-verify.sh` · `AUDIT_REPORT`
✓ Função dedicada de checagem de segurança que acumula padrões encontrados e classifica como PASS ou WARN — `scripts/pre-verify.sh` · `check_safety`

### yhyatt/dishonest-code-audit — descartar

- Código: 108 arquivos, 32 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: é uma skill de auditoria de código simulado/desonesto (stubs que mentem na UI) em Python, não um componente de agente. A ideia de detector de simulação e de falhar alto em vez de silencioso pode inspirar o item 13.5, mas o código em si não serve.
- Já no plano: 13.5 (detector de simulação) cobre o espírito da ideia; nada do mecanismo em específico

✓ Único arquivo de código do repositório é um script Python de ~32 KB que agrega relatórios de auditoria; todo o resto é Markdown (skills, perfis) e fixtures de teste — não há biblioteca ou serviço reutilizável — `skills/dishonest-code-audit/lib/aggregate.py` · `parse_report`
✓ Faz parse determinístico de blocos '### Finding ID:' em relatórios SAFE-FAIL-AUDIT.md e MOCK-STUB-AUDIT.md, falhando alto (exit não-zero) em campo obrigatório ausente ou severidade desconhecida — `skills/dishonest-code-audit/lib/aggregate.py` · `HEADER_RE`
✓ Campos são um conjunto fechado (Severity, File, Line, User-visible lie, Evidence, Recommended fix, Fix size, Confidence); linha 'Capital: palavra' fora do conjunto é tratada como continuação do campo anterior para não truncar evidência — `skills/dishonest-code-audit/lib/aggregate.py` · `ALL_ALLOWED_FIELDS`
✓ Deduplicação por chave primária (caminho normalizado, linha primária), com fallback de similaridade Jaccard (limiar 0.6) sobre 'User-visible lie' quando a linha é desconhecida, restrito ao mesmo arquivo — `skills/dishonest-code-audit/lib/aggregate.py` · `deduplicate`
✓ Ao fundir achados duplicados, mantém a severidade máxima (ranking HIGH>MEDIUM>LOW>FALSE-POSITIVE/INTENTIONAL) e registra a divergência textual entre as duas fontes — `skills/dishonest-code-audit/lib/aggregate.py` · `merge_pair`
✓ Normaliza rótulos de severidade com aliases ('FP', 'FALSE-POSITIVE / INTENTIONAL' → INTENTIONAL) antes de validar contra o vocabulário canônico — `skills/dishonest-code-audit/lib/aggregate.py` · `normalize_severity`
✓ Saída dupla: AGGREGATE.json como fonte única da verdade e esqueleto Markdown com placeholders LLM_FILL para as partes narrativas — `skills/dishonest-code-audit/lib/aggregate.py` · `MergedFinding`
✗ Cobertura de teste por fixtures multi-linguagem (Rust/Axum, Go, Next.js, FastAPI, Sinatra) com expected.json, e perfis de stub por linguagem em Markdown — `tests/fixtures/rust-axum/expected.json` · `expected.json`

### yjn279/trinity — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore de 15 arquivos contém apenas Markdown e JSON; bytes de código por linguagem: nenhum — `README.md` · `Trinity`
✓ Agentes são descritos apenas como documentos de prompt — `agents/generator.md` · `generator`
✓ Agentes são descritos apenas como documentos de prompt — `agents/evaluator.md` · `evaluator`
✓ Outros comandos em Markdown, sem implementação — `commands/plan.md` · `plan`
✓ Outros comandos em Markdown, sem implementação — `commands/review.md` · `review`
✓ Outros comandos em Markdown, sem implementação — `commands/run.md` · `run`
✗ Comandos do 'plugin' são definições em Markdown, não código — `commands/fix.md` · `fix`
✗ Manifesto de distribuição como plugin do Claude Code, não componente Rust — `.claude-plugin/plugin.json` · `plugin`

### ykdojo/superdevflow — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas SKILL.md e arquivos de plugin do Claude Code; nenhum arquivo de código (bytes de código: nenhuma) — `README.md` · `superdevflow`
✓ Skill 'clone' definida apenas como documentação de prompt, sem implementação — `skills/clone/SKILL.md` · `clone`
✓ Skill 'handoff' definida apenas como documentação de prompt, sem implementação — `skills/handoff/SKILL.md` · `handoff`
✓ Skill 'half-clone' definida apenas como documentação de prompt, sem implementação — `skills/half-clone/SKILL.md` · `half-clone`
✓ Skill 'review-claudemd' definida apenas como documentação de prompt, sem implementação — `skills/review-claudemd/SKILL.md` · `review-claudemd`
✗ Arquivo de manifesto de marketplace do Claude Code, não componente executável — `.claude-plugin/marketplace.json` · `marketplace`

### yn01/claude-plugins — descartar

- Código: 279 arquivos, 9 KB; linguagens: mjs 105 arq., sh 5 arq., ps1 2 arq., py 2 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença na raiz; alguns plugins têm LICENSE próprio (tipo não indicado))
- Serve ao zylos: Nada de direto: é ecossistema fechado de plugins do Claude Code (JS/markdown), não biblioteca nem protocolo. No máximo, o padrão de hooks consultativos de gate e de dispatcher por profundidade de tarefa já está coberto por itens análogos do plano.
- Já no plano: 37.3 (ganchos do laço do agente), 37.13 (subagentes declarados em arquivo), F27 (MCP completo), 32.9 (integridade de plugins)

✓ Plugins de apresentação (genpptx e slide-revive, que duplicam o mesmo código) instalam dependências npm na primeira execução e rodam scripts Node via wrapper shell — `plugins/genpptx/scripts/run.sh` · `run.sh`
✓ Registro extensível de layouts de slides com busca por nome, erro para layout desconhecido e funções de listagem — `plugins/genpptx/scripts/src/layouts/index.mjs` · `getLayoutBuilder`
✓ Sistema de temas com registro em runtime e carregamento de temas do projeto a partir de arquivos .mjs no diretório de trabalho — `plugins/genpptx/scripts/src/themes/index.mjs` · `loadProjectThemes`
✓ A maior parte do repositório são arquivos markdown de comandos, agentes e templates para o Claude Code, não código executável independente — `plugins/devteam/agents/orchestrator.md` · `orchestrator.md`
✗ Hook pre-commit apenas consultativo: conta 'gates' abertos em arquivos .md de .dev-force/gate/active e avisa, sem bloquear o commit — `plugins/dev-forge/hooks/pre-commit.sh` · `pre-commit.sh`
✗ Versão PowerShell do mesmo hook para Windows, verificando linhas 'open' antes de commits — `plugins/dev-forge/hooks/pre-commit.ps1` · `pre-commit.ps1`

### yofine/mexus-agent-team — descartar

- Código: 35 arquivos, 62 KB; linguagens: mjs 5 arq., ts 3 arq., tsx 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: F31 (31.1–31.9) e 34.3/37.13/37.15 já cobrem coordenação de agentes, kanban de conversas e subagentes com muito mais infraestrutura

✓ Coordenação de agentes é 100% baseada em arquivos Markdown: o kanban.md é explicitamente o protocolo de comunicação, sem transporte A2A externo — `scripts/start-mission.mjs` · `startMission`
✓ Painel web em React/Vite que só lê e parseia os Markdowns das missões via API HTTP local, com polling de 1,5 s — `skills/board/board-app/src/App.tsx` · `App`
✓ Servidor HTTP em Node que expõe /api/agent-team lendo mission.md/kanban.md/agents.md do disco e gerencia o processo Vite — `scripts/start-board.mjs` · `probePort`
✓ Status CLI que parseia blocos de tarefa do kanban.md por regex (To/From/Scope) e conta tarefas por agente — `scripts/status.mjs` · `parseTasks`
✓ Sincronização de roster acumulando histórico de trabalho dos agentes no agents.md a partir de tarefas Done revisadas — `scripts/sync-roster.mjs` · `syncRoster`
✓ Nomes de agentes sorteados de uma lista fixa (Ars Goetia) e detecção trivial de idioma por regex CJK — `scripts/start-mission.mjs` · `pickAgentName`
✗ Teste de fumaça é o único teste do repositório; sem licença declarada — `tests/standalone-smoke.test.mjs` · `standalone-smoke.test.mjs`

### xavierbriand/product-dev-agent — indisponível

repositório inexistente ou privado
