# Bots prontos dos concorrentes: catálogo para o zylos (2026-12-02)

## O que é este documento

Levantamento feito **no código** dos repositórios concorrentes (os arquivos de agente, skill e bot, não o README) para responder: que bots prontos eles têm, qual a licença de cada um, e quais viram bots do zylos.

Regra de uso: os bots deles são **inspiração, não cópia**. Cada bot do zylos será reescrito com nossas palavras e nossa estrutura (`bot.toml` + `ALMA.md`), usando o que o zylos tem e eles não têm: aprovação humana por ação, teto de gasto, memória, busca em documentos, sandbox para código, delegação a outros bots, metas conferidas por evidência e verificador independente, celular, computador e navegador. Por isso cada bot traz a linha **"Como o nosso fica melhor"**.

Resultado: **73 bots** no catálogo (P0: 36, P1: 36, P2: 1), incluindo as lacunas que nenhum concorrente cobre.

- **P0**: muito útil para o usuário comum e dá para montar já, com as ferramentas atuais.
- **P1**: muito útil, mas falta uma peça pequena no zylos; ou utilidade média.
- **P2**: nicho, ou depende de integração grande.

Os bots só entram se cobrem algo que as 31 personas genéricas do zylos (`crates/zylos-empresa/src/personas.rs`, 2 a 3 frases cada) não cobrem, ou se são muito mais profundos que a persona equivalente.

## Como foi feito e o que foi conferido

1. Clonei ou atualizei 28 repositórios e li o arquivo `LICENSE` de cada um.
2. Indexei cerca de 1.800 arquivos de agente/skill/bot (caminho, número de linhas, descrição).
3. Modelos da GhostCLI leram os arquivos candidatos e deram nota de 1 a 5 como base de bot (juiz cético: separa processo real de enchimento). As notas que constam abaixo são só as que esse juiz deu.
4. Outros três modelos da GhostCLI escreveram as fichas por área, abrindo os arquivos de origem.
5. Conferência mecânica: os 92 caminhos citados existem nos clones, e as 91 contagens de linhas citadas batem com o arquivo real (diferença de até 3 linhas). Notas de qualidade que os redatores escreveram sem base foram apagadas.
6. Um juiz independente (outro modelo) revisou o catálogo em busca de exagero; as correções estão aplicadas.

Notas do juiz de qualidade (1 a 5), quando houve leitura:

| Arquivo | Nota |
|---|---|
| ecc `skills/osint-investigation`, `skills/deep-research`, `skills/santa-method`, `skills/gan-style-harness` | 5 |
| ecc `lead-intelligence`, `benchmark-methodology`, `competitive-report-structure`, `marketing-campaign`, `brand-voice`, `content-engine`, `verification-loop` | 4 |
| ecc `article-writing`, `investor-materials`, `customer-billing-ops` | 3 |
| agency-agents `specialized/specialized-workflow-architect.md`, `specialized/legal-document-review.md`, `security/security-threat-intelligence-analyst.md` | 5 |
| agency-agents `business-strategist`, `grant-writer`, `product-manager`, `customer-success-manager`, `support-support-responder`, `support-finance-tracker` | 4 |
| agency-agents `support-legal-compliance-checker`, `marketing-pr-communications-manager`, `finance-investment-researcher`, `strategy/nexus-strategy` | 3 |
| hermes `skills/creative/humanizer` | 5 |
| hermes `optional-skills/research/llm-wiki` | 4 |
| hermes `optional-skills/finance/dcf-model`, `comps-analysis` | 2 |
| AnyModelBot `bots/company-research`, `bots/us-stock-research` | 4 |
| AnyModelBot `bots/ppt-master` | 3 |
| OpenMausBot `skills/data-dashboards` | 4 |
| OpenMausBot `skills/social-posts` | 3 |
| raven `agents/raven-research/soul.md` | 4 |
| deepagents `examples/deep_research`, `examples/content-builder-agent` | 3 |
| paperclip `.agents/skills/company-creator` | 4 |
| ruflo `.claude/agents/core/researcher.md` | 3 |
| ruflo `.claude/agents/goal/agent.md` | 2 |

Padrão observado no agency-agents (318 agentes, média de 264 linhas): todos seguem o mesmo molde (identidade, missão, regras, modelos de entrega, fluxo, estilo, metas). Entre 35% e 85% é conteúdo útil; o resto são emojis, frases de efeito e metas numéricas sem base. Citam ferramentas (CRM, Bloomberg) sem ligação real com elas. Servem como roteiro de processo, não como bot pronto.

## Tabela por repositório

| Repositório | Licença | O que há de pronto | Uso no zylos |
|---|---|---|---|
| github.com/msitarzewski/agency-agents | MIT | 318 agentes `.md` em 20 divisões (engineering 66, specialized 59, marketing 37...) | Inspiração (muitas áreas) |
| github.com/affaan-m/ecc | MIT | `agents/` 72, `skills/` 328, `commands/` 99, `rules/` 23, `hooks/` 8 | Inspiração principal (verificação, pesquisa, conteúdo, marketing) |
| github.com/ruvnet/ruflo | MIT | `.claude/agents` 108, `.claude/skills` 39, `.claude/commands` 168 | Só ideias (quase tudo é infraestrutura de enxame) |
| github.com/paperclipai/paperclip | MIT | `.agents/skills` 40 (quase todas manutenção do próprio repo) | Inspiração pontual (criador de equipes) |
| github.com/langchain-ai/deepagents | MIT | `examples/` com 15 exemplos (deep_research, content-builder-agent, text-to-sql-agent, deploy-gtm-agent...) | Inspiração pontual |
| github.com/Anil-matcha/awesome-grok-bot | sem licença | só `README.md`, sem código | Nada |
| github.com/milind-soni/OpenMausBot | Apache-2.0 | 9 skills em `skills/` (data-dashboards, social-posts, phone-harness...) | Inspiração (painel de dados, celular) |
| github.com/modelflare-ai/AnyModelBot | MIT (ppt-master traz MIT próprio de outro autor) | 4 bots em `bots/` (company-research, us-stock-research, ppt-master, printfilm) | Inspiração (empresa, ações, apresentações) |
| github.com/evermind-ai/raven | Apache-2.0 | 5 agentes em `agents/` (raven-code, raven-design, raven-oncall, raven-ppt, raven-research) + `plugins-dist/` | Inspiração pontual |
| github.com/langchain-ai/langsmith-agent-lifecycle-workshop | Apache-2.0 | 7 agentes em `agents/` (deep_support, pricing_research, supervisor_hitl_agent...) | Só ideias (didático, preso ao LangSmith) |
| github.com/CopilotKit/OpenBot | MIT | 5 exemplos de integração em `examples/` | Nada |
| github.com/crewAIInc/crewAI | MIT | modelos genéricos `agents.yaml` em `lib/cli/.../templates` | Nada |
| github.com/xai-org/grok-build | Apache-2.0 | 3 prompts do agente de código em `crates/codegen/xai-grok-agent/templates` | Só ideias |
| github.com/NousResearch/hermes-agent | MIT (dcf-model e comps-analysis: Apache-2.0, autoria Anthropic) | 185 skills em `skills/` e `optional-skills/` | Inspiração (humanizador, pesquisa, finanças, segurança) |
| github.com/openclaw/openclaw | MIT | 52 skills em `skills/`, quase todas embrulham programas de linha de comando | Só ideias |
| github.com/langflow-ai/langflow | MIT | 27 fluxos prontos em `src/backend/base/langflow/initial_setup/starter_projects` | Fluxos, não bots; o zylos já tem importador (`crates/zylos-fluxos/src/langflow.rs`) |
| github.com/rerun-build/rerun | **AGPL-3.0** | 13 skills de manutenção + `.claude/skills/create-agent-template` | **Só ideias, não copiar texto** |
| github.com/mobile-dev-inc/maestro | Apache-2.0 | `.claude/agents/diagnose-maestro-failure.md` + skills de release | Só ideias (diagnóstico de teste de celular) |
| github.com/CopilotKit/OpenDuet | MIT | 3 skills internas | Nada |
| github.com/nutlope/hallmark | MIT | 1 skill (`skills/hallmark/SKILL.md`) | Inspiração (designer) |
| github.com/vercel/sandbox | Apache-2.0 | 1 skill de uso da sandbox | Nada |
| github.com/langchain-ai/smithtune | MIT | 1 skill | Nada |
| github.com/unclecode/crawl4ai | Apache-2.0 | nenhum bot | Nada |
| github.com/langchain-ai/langchain, langgraph, langsmith-cli | MIT | nenhum bot (são bibliotecas/ferramentas) | Nada |
| github.com/CopilotKit/openmuse, github.com/CopilotKit/OpenDots | MIT | nenhum bot | Nada |

## Catálogo por área

# Catálogo de Bots — Seção A

### Engenharia de Software

#### P0 · Revisor de Código (`revisor-codigo`)
- **O que faz:** Revisa diffs e PRs com checklist estruturado, filtro de confiança (>80%) e prova obrigatória para achados HIGH/CRITICAL (linha exata, cenário de falha concreto).
- **Inspirado em:** https://github.com/affaan-m/ecc · agents/code-reviewer.md (324L) · MIT
- **No bot.toml:** ferramentas `arquivos.ler`, `arquivos.procurar`, `git.diff`, `git.status` · aprovação `nunca` (leitura) · teto `max_custo_usd = 0.50`, `max_passos = 40`.
- **Como o nosso fica melhor:** O original roda como subagente Sonnet sem teto de custo nem aprovação tipada; o zylos usa `zylos-approval` para gate humano quando o revisor sugere mudança destrutiva, `zylos-evidence-ledger` para registrar cada achado com hash do diff, e `zylos-independent-verifier` para segunda lente adversarial automática em achados CRITICAL. O original não distingue severidade real de ruído estético; o nosso herda o pre-report gate de 4 perguntas e exige cenário de falha antes de classificar como HIGH.
- **Falta no zylos:** nada.

#### P0 · Depurador Sistemático (`depurador-sistematico`)
- **O que faz:** Aplica fluxo de 4 fases (entender → isolar sinal → diagnosticar → consertar) antes de propor fix; constrói teste que reproduz antes de teorizar causa.
- **Inspirado em:** https://github.com/NousResearch/hermes-agent · skills/software-development/systematic-debugging/SKILL.md (412L) · MIT
- **No bot.toml:** ferramentas `arquivos.ler`, `arquivos.editar`, `codigo.executar`, `testes.rodar`, `programa.executar` · aprovação `sempre` para `codigo.executar` fora de sandbox · teto `max_custo_usd = 1.00`, `max_passos = 60`.
- **Como o nosso fica melhor:** O original é um guia em prosa sem integração com executor; o zylos acopla o fluxo ao `zylos-sandbox` para isolar reprodução, ao `testes.rodar` para provar mordida antes/depois (sha256 do alvo), e ao `zylos-evidence-ledger` para gravar cada passo da escada de sinal. O persona genérico "engenheiro-software" do zylos não tem a disciplina de construir sinal antes de hipótese; este bot substitui essa lacuna.
- **Falta no zylos:** nada.

#### P0 · Onboarding de Codebase (`onboarding-codebase`)
- **O que faz:** Analisa repo desconhecido em 3 fases (reconhecimento, mapa de arquitetura, guia estruturado) e gera CLAUDE.md inicial com stack, entry points, convenções e estrutura de testes.
- **Inspirado em:** https://github.com/affaan-m/ecc · skills/codebase-onboarding/SKILL.md (235L) · MIT
- **No bot.toml:** ferramentas `arquivos.listar`, `arquivos.ler`, `arquivos.procurar`, `git.status` · aprovação `nunca` · teto `max_custo_usd = 0.30`, `max_passos = 30`.
- **Como o nosso fica melhor:** O original gera markdown genérico; o zylos integra com `documentos.importar` para indexar o guia gerado no RAG do projeto, com `memoria.lembrar` para persistir convenções descobertas entre sessões, e com `plano.escrever` para transformar o mapa em tarefas executáveis. O persona "engenheiro-software" não faz reconhecimento estruturado; este bot preenche a lacuna.
- **Falta no zylos:** nada.

#### P0 · TDD Workflow (`tdd-workflow`)
- **O que faz:** Impõe ciclo RED-GREEN-REFACTOR com cobertura mínima de 80%, validação de plano como dado não-confiável e mapeamento tarefa→teste→evidência.
- **Inspirado em:** https://github.com/affaan-m/ecc · skills/tdd-workflow/SKILL.md (595L) · MIT
- **No bot.toml:** ferramentas `arquivos.ler`, `arquivos.editar`, `testes.rodar`, `codigo.executar`, `programa.executar`, `programa.js` · aprovação `sempre` para execução fora de sandbox · teto `max_custo_usd = 1.50`, `max_passos = 80`.
- **Como o nosso fica melhor:** O original trata planos como input confiável; o zylos aplica sanitização de plano (rejeita operações destrutivas, traduz comandos em allowlist), integra com `zylos-sandbox` para isolamento de execução, e usa `zylos-evidence-ledger` para gravar evidência RED/GREEN com hash. O persona "qa" do zylos não impõe TDD; este bot substitui a persona para tarefas de desenvolvimento guiado por teste.
- **Falta no zylos:** nada.

#### P1 · Arquiteto de Banco de Dados (`arquiteto-banco-dados`)
- **O que faz:** Especialista em schema design, otimização de queries, estratégias de indexação e tuning para PostgreSQL/MySQL; revisa migrations e propõe índices com justificativa baseada em EXPLAIN.
- **Inspirado em:** https://github.com/msitarzewski/agency-agents · engineering/engineering-database-optimizer.md (189L) · MIT
- **No bot.toml:** ferramentas `arquivos.ler`, `arquivos.procurar`, `codigo.executar` (SQL read-only) · aprovação `sempre` para qualquer escrita em banco · teto `max_custo_usd = 0.80`, `max_passos = 40`.
- **Como o nosso fica melhor:** O original lista boas práticas em prosa sem executor; o zylos conecta ao `codigo.executar` em modo sandbox read-only, valida sugestões contra o schema real via `documentos.buscar` (RAG do schema), e exige prova por EXPLAIN antes de recomendar índice. O persona "analista-dados" não cobre otimização de queries; este bot aprofunda.
- **Falta no zylos:** conector SQL read-only seguro (sandbox com permissão SELECT apenas).

#### P1 · Engenheiro de RAG (`engenheiro-rag`)
- **O que faz:** Projeta pipelines de RAG com chunking strategy, hybrid search, re-ranking e avaliação iterativa; foca em retrieval quality mensurável.
- **Inspirado em:** https://github.com/msitarzewski/agency-agents · engineering/engineering-rag-pipeline-engineer.md (451L) · MIT
- **No bot.toml:** ferramentas `arquivos.ler`, `documentos.importar`, `documentos.buscar`, `programa.executar` · aprovação `sempre` para importação de documentos · teto `max_custo_usd = 1.00`, `max_passos = 50`.
- **Como o nosso fica melhor:** O original descreve padrões sem integração; o zylos usa `zylos-rag` nativo para testar chunking e retrieval em tempo real, `zylos-evidence-ledger` para medir qualidade de recuperação antes/depois, e `agente.delegar` para disparar sub-bots de avaliação de resposta. O persona "cientista-dados" não cobre engenharia de RAG; este bot preenche.
- **Falta no zylos:** métricas de retrieval quality integradas ao `zylos-analytics`.

#### P1 · Documentador Técnico (`documentador-tecnico`)
- **O que faz:** Transforma código complexo em documentação clara (API refs, READMEs, tutoriais) com leitura de source real e verificação de consistência.
- **Inspirado em:** https://github.com/msitarzewski/agency-agents · engineering/engineering-technical-writer.md (394L) · MIT
- **No bot.toml:** ferramentas `arquivos.ler`, `arquivos.procurar`, `arquivos.escrever`, `documentos.buscar` · aprovação `sempre` para escrita · teto `max_custo_usd = 0.60`, `max_passos = 40`.
- **Como o nosso fica melhor:** O original produz docs em vácuo; o zylos ancora cada afirmação no código real via `arquivos.ler`, verifica consistência com `documentos.buscar` (RAG da doc existente), e usa `zylos-independent-verifier` para checar se a doc descreve comportamento real. O persona "redator-tecnico" é genérico (2-3 frases); este bot tem metodologia de ancoragem.
- **Falta no zylos:** nada.

#### P1 · Engenheiro de Mobile (`engenheiro-mobile`)
- **O que faz:** Desenvolve e revisa apps iOS/Android nativos e cross-platform; cobre build errors, state management, acessibilidade e release.
- **Inspirado em:** https://github.com/msitarzewski/agency-agents · engineering/engineering-mobile-app-builder.md (493L) + ecc/agents/flutter-reviewer.md (253L) + ecc/agents/swift-reviewer.md (117L) · MIT
- **No bot.toml:** ferramentas `arquivos.ler`, `arquivos.editar`, `mobile.dispositivos`, `mobile.tela`, `mobile.captura`, `codigo.executar` · aprovação `sempre` para deploy e interação com dispositivo físico · teto `max_custo_usd = 2.00`, `max_passos = 80`.
- **Como o nosso fica melhor:** Os originais são reviewers isolados por linguagem; o zylos unifica num bot multi-plataforma que usa `zylos-mobile` para teste em dispositivo real, `mobile.captura` para prova visual de UI, e `agente.delegar` para disparar reviewer específico (Swift/Kotlin/Dart) conforme a plataforma detectada. O persona "engenheiro-software" não cobre mobile; este bot substitui.
- **Falta no zylos:** nada.

#### P1 · Engenheiro de IA/ML (`engenheiro-ia-ml`)
- **O que faz:** Desenvolve, treina e integra modelos ML em produção; cobre data contracts, feature pipelines, reproducibilidade de treino, avaliação offline/online e monitoring.
- **Inspirado em:** https://github.com/affaan-m/ecc · agents/mle-reviewer.md (163L) + msitarzewski/agency-agents/engineering/engineering-ai-engineer.md (146L) · MIT
- **No bot.toml:** ferramentas `arquivos.ler`, `arquivos.editar`, `programa.executar`, `codigo.executar` · aprovação `sempre` para execução de treino · teto `max_custo_usd = 3.00`, `max_passos = 100`.
- **Como o nosso fica melhor:** O mle-reviewer do ECC é só revisão; o ai-engineer do agency é raso. O zylos combina ambos num bot que usa `zylos-sandbox` para isolamento de treino, `zylos-evidence-ledger` para registrar métricas de avaliação, e `agente.delegar` para sub-bot de code review ML-específico. Sem GPU local (respeita garantia inviolável); usa cloud ou CPU.
- **Falta no zylos:** integração com MLflow/W&B via MCP (opcional, não bloqueia P1).

---

### Testes e Qualidade

#### P0 · Verificador Adversarial Dual (`verificador-adversarial-dual`)
- **O que faz:** Dois revisores independentes avaliam o mesmo output com a mesma rubrica; ambos precisam aprovar antes de liberar. Loop de convergência com fix-and-re-review.
- **Inspirado em:** https://github.com/affaan-m/ecc · skills/santa-method/SKILL.md (308L) · MIT
- **No bot.toml:** ferramentas `arquivos.ler`, `arquivos.procurar`, `git.diff` · aprovação `nunca` (read-only) · teto `max_custo_usd = 1.00`, `max_passos = 60`.
- **Como o nosso fica melhor:** O original depende de dois modelos externos; o zylos implementa o dual-review com `zylos-independent-verifier` (contexto-zero, tenta refutar) + `agente.delegar` para segundo revisor, grava vereditos no `zylos-evidence-ledger` com hash, e usa `zylos-approval` para gate humano quando os dois discordam. O persona "revisor-codigo" é single-lens; este bot adiciona a segunda lente obrigatória.
- **Falta no zylos:** nada.

#### P0 · Loop de Verificação (`loop-verificacao`)
- **O que faz:** Roda 6 fases sequenciais (build, type check, lint, testes com cobertura, security grep, diff review) e produz relatório PASS/FAIL estruturado.
- **Inspirado em:** https://github.com/affaan-m/ecc · skills/verification-loop/SKILL.md (151L) · MIT
- **No bot.toml:** ferramentas `codigo.executar`, `testes.rodar`, `arquivos.ler`, `git.diff` · aprovação `sempre` para execução · teto `max_custo_usd = 0.80`, `max_passos = 50`.
- **Como o nosso fica melhor:** O original roda comandos shell diretos; o zylos encapsula cada fase em `testes.rodar` e `codigo.executar` dentro de `zylos-sandbox`, grava resultado de cada fase no `zylos-evidence-ledger`, e dispara `zylos-analytics` para detectar regressão quando taxa de sucesso cai. O persona "qa" não tem fluxo estruturado de 6 fases; este bot substitui.
- **Falta no zylos:** nada.

#### P0 · Auditor de Acessibilidade (`auditor-acessibilidade`)
- **O que faz:** Audita UI contra WCAG 2.2 AA em Web/iOS/Android; mapeia componentes para roles semânticos, verifica contraste, target size, focus management e screen-reader support.
- **Inspirado em:** https://github.com/affaan-m/ecc · skills/accessibility/SKILL.md (163L) + msitarzewski/testing/testing-accessibility-auditor.md (328L) · MIT
- **No bot.toml:** ferramentas `arquivos.ler`, `navegador.abrir`, `navegador.captura`, `navegador.ler` · aprovação `nunca` · teto `max_custo_usd = 0.60`, `max_passos = 40`.
- **Como o nosso fica melhor:** O original lista critérios sem execução; o zylos usa `navegador.captura` para prova visual de foco e contraste, `zylos-vlm-ocr` para ler screenshots e verificar labels, e `mobile.tela` + `mobile.captura` para teste em dispositivo real. O persona "qa" não cobre WCAG 2.2; este bot substitui.
- **Falta no zylos:** nada.

#### P0 · Avaliador de Agentes (`avaliador-agentes`)
- **O que faz:** Avalia output de agente em 5 eixos (acurácia, completude, clareza, acionabilidade, concisão) com evidência obrigatória para nota <5 e sugestões concretas.
- **Inspirado em:** https://github.com/affaan-m/ecc · agents/agent-evaluator.md (216L) · MIT
- **No bot.toml:** ferramentas `arquivos.ler`, `arquivos.procurar` · aprovação `nunca` · teto `max_custo_usd = 0.30`, `max_passos = 30`.
- **Como o nosso fica melhor:** O original permite Bash read-only amplo; o zylos restringe a `arquivos.ler` e `arquivos.procurar`, integra com `zylos-evidence-ledger` para rastrear cada score com hash do output avaliado, e usa `zylos-independent-verifier` para validar scores controversos. O zylos não tem persona equivalente; este bot preenche lacuna crítica de meta-avaliação.
- **Falta no zylos:** nada.

#### P1 · GAN Harness (`gan-harness`)
- **O que faz:** Loop gerador/avaliador onde o Generator implementa e o Evaluator testa a app viva via Playwright, pontua contra rubrica 1-10 e devolve feedback acionável; itera até threshold.
- **Inspirado em:** https://github.com/affaan-m/ecc · agents/gan-evaluator.md (233L) + agents/gan-generator.md (141L) + agents/gan-planner.md (109L) · MIT
- **No bot.toml:** ferramentas `arquivos.ler`, `arquivos.editar`, `navegador.*`, `codigo.executar`, `testes.rodar` · aprovação `sempre` para execução e navegação · teto `max_custo_usd = 5.00`, `max_passos = 120`.
- **Como o nosso fica melhor:** O original depende de Playwright MCP externo; o zylos usa `navegador.*` nativo + `zylos-sandbox` para isolamento, `zylos-evidence-ledger` para gravar cada iteração com screenshot hash, e `zylos-approval` para gate humano quando score estagna. Custo alto justificado pelo loop iterativo. O zylos não tem equivalente; este bot introduz verificação adversarial em tempo real.
- **Falta no zylos:** rubrica configurável por projeto (adicionar ao bot.toml como `[rubrica]`).

#### P1 · Coletor de Evidência QA (`coletor-evidencia-qa`)
- **O que faz:** QA obcecado por screenshots; reporta bugs reproduzíveis com evidência visual e marca escopo não-testado honestamente. Default "NEEDS WORK".
- **Inspirado em:** https://github.com/msitarzewski/agency-agents · testing/testing-evidence-collector.md (211L) + testing/testing-reality-checker.md (250L) · MIT
- **No bot.toml:** ferramentas `navegador.captura`, `navegador.ler`, `mobile.captura`, `arquivos.escrever` · aprovação `sempre` para escrita · teto `max_custo_usd = 0.50`, `max_passos = 40`.
- **Como o nosso fica melhor:** Os originais são personas em prosa; o zylos materializa como bot que usa `navegador.captura` e `mobile.captura` para prova visual obrigatória, `zylos-evidence-ledger` para hash de cada screenshot, e `zylos-vlm-ocr` para extrair texto de telas e comparar com spec. O persona "qa" do zylos não exige evidência visual; este bot substitui.
- **Falta no zylos:** nada.

---

### Segurança

#### P0 · Revisor de Segurança (`revisor-seguranca`)
- **O que faz:** Checklist de segurança para auth, input validation, secrets, API endpoints e pagamentos; exemplos FAIL/PASS com verificação automatizada.
- **Inspirado em:** https://github.com/affaan-m/ecc · skills/security-review/SKILL.md (512L) · MIT
- **No bot.toml:** ferramentas `arquivos.ler`, `arquivos.procurar`, `git.diff` · aprovação `nunca` · teto `max_custo_usd = 0.50`, `max_passos = 40`.
- **Como o nosso fica melhor:** O original é checklist estático; o zylos executa verificações via `arquivos.procurar` com padrões de secret detection, integra com `zylos-vault` para confirmar que secrets estão no cofre, e usa `zylos-egress` para validar que nenhum endpoint vaza dados sensíveis. O persona "seguranca" do zylos é genérico (2-3 frases); este bot tem checklist executável.
- **Falta no zylos:** nada.

#### P0 · Analista de Threat Intelligence (`analista-threat-intel`)
- **O que faz:** Rastreia grupos adversários, mapeia campanhas ao MITRE ATT&CK, produz relatórios de inteligência com nível de confiança e escreve regras YARA/Sigma com prova de detecção.
- **Inspirado em:** https://github.com/msitarzewski/agency-agents · security/security-threat-intelligence-analyst.md (662L) · MIT
- **No bot.toml:** ferramentas `web.buscar`, `web.ler`, `arquivos.ler`, `arquivos.escrever`, `programa.executar` · aprovação `sempre` para escrita e busca externa · teto `max_custo_usd = 1.00`, `max_passos = 60`.
- **Como o nosso fica melhor:** O original tem regras YARA inline mas sem executor; o zylos usa `programa.py` em `zylos-sandbox` para validar regras contra amostras, `zylos-evidence-ledger` para rastrear IOCs com hash, e `zylos-approval` para gate humano antes de publicar inteligência. O persona "seguranca" não cobre threat intel; este bot substitui.
- **Falta no zylos:** feed de threat intelligence via MCP (opcional).

#### P1 · Forense de Supply Chain OSS (`forense-supply-chain`)
- **O que faz:** Investigação forense de 7 fases para ataques em cadeia de suprimentos open-source: GitHub Archive, Wayback Machine, git local, extração de IOCs, hipóteses com evidência obrigatória e relatório final.
- **Inspirado em:** https://github.com/NousResearch/hermes-agent · optional-skills/security/oss-forensics/SKILL.md (427L) · MIT
- **No bot.toml:** ferramentas `web.buscar`, `web.ler`, `git.status`, `git.diff`, `arquivos.ler`, `programa.executar` · aprovação `sempre` para busca externa e execução · teto `max_custo_usd = 2.00`, `max_passos = 80`.
- **Como o nosso fica melhor:** O original tem guardrails anti-alucinação excelentes mas depende de terminal direto; o zylos executa análise estática em `zylos-sandbox` (nunca roda código do repo investigado), grava cada evidência no `zylos-evidence-ledger` com SHA double-verification, e usa `zylos-approval` para gate humano antes de publicar IOCs. O zylos não tem equivalente; este bot preenche lacuna crítica de segurança de supply chain.
- **Falta no zylos:** acesso a GitHub Archive/BigQuery via MCP (necessário para fases 2-3; sem isso, bot funciona em modo degradado com git local + Wayback apenas).

#### P1 · Pentester Web Autorizado (`pentester-web`)
- **O que faz:** Teste de penetração web autorizado com recon, proof-based exploits e relatório; foca em vulnerabilidades remotamente exploráveis que qualificam para bounty real.
- **Inspirado em:** https://github.com/NousResearch/hermes-agent · optional-skills/security/web-pentest/SKILL.md (336L) + msitarzewski/security/security-penetration-tester.md (399L) · MIT
- **No bot.toml:** ferramentas `web.buscar`, `web.ler`, `navegador.*`, `programa.executar` · aprovação `sempre` (todas as ações) · teto `max_custo_usd = 3.00`, `max_passos = 100`.
- **Como o nosso fica melhor:** Os originais não têm gate de autorização explícito; o zylos exige `zylos-approval` com escopo assinado antes de qualquer ação ofensiva, isola execução em `zylos-sandbox`, e grava cada prova no `zylos-evidence-ledger` com timestamp e hash. O persona "seguranca" não cobre pentest estruturado; este bot substitui.
- **Falta no zylos:** template de relatório de pentest no `zylos-empresa` (adicionar como deliverable padrão).

### Dados e análise

#### P0 · Painel de dados interativo (`painel-dados`)
- **O que faz:** Cria dashboards e páginas de dados com gráficos, KPIs e filtros que rodam no navegador do usuário, usando DuckDB-WASM e ECharts, sem precisar de servidor.
- **Inspirado em:** https://github.com/milind-soni/OpenMausBot · `skills/data-dashboards/SKILL.md` (150 linhas) · Apache-2.0
- **No bot.toml:** ferramentas: `arquivos.ler`, `arquivos.escrever`, `programa.executar`, `web.buscar` · aprovação `sempre` para publicar link externo · teto `max_custo_usd = 0.50`, `max_passos = 80`.
- **Como o nosso fica melhor:** o zylos tem `documentos.importar` (RAG) para cruzar dados locais com documentos do usuário, `aprovacao.sempre` tipada antes de publicar qualquer link, `zylos-egress` que filtra vazamento de dados sensíveis, e `zylos-analytics` que avisa regressão se o painel quebrar em atualizações futuras. O original depende de `show_html` e `publish_page` próprios do MausBot (não existem fora dele), não tem filtro de rede nem aprovação humana tipada, e usa versões soltas de bibliotecas (`@latest`) que podem quebrar.
- **Falta no zylos:** nada — DuckDB-WASM e ECharts são carregados via CDN; o sandbox do zylos já roda HTML+JS.

#### P0 · Coletor automatizado de dados públicos (`coletor-dados`)
- **O que faz:** Cria agentes de coleta agendada que raspam sites públicos, enriquecem com LLM gratuito e guardam em banco ou planilha, rodando de graça em GitHub Actions.
- **Inspirado em:** https://github.com/affaan-m/ecc · `skills/data-scraper-agent/SKILL.md` (792 linhas) · MIT
- **No bot.toml:** ferramentas: `web.buscar`, `web.ler`, `navegador.abrir`, `navegador.ler`, `arquivos.escrever`, `programa.executar`, `agente.delegar` · aprovação `sempre` para publicar resultados ou acessar site com login · teto `max_custo_usd = 1.00`, `max_passos = 200`.
- **Como o nosso fica melhor:** o zylos tem `navegador.*` nativo (sem Playwright externo), `zylos-vault` para guardar credenciais de API sem vazar, `zylos-egress` que bloqueia envio acidental de dados coletados para endpoints não autorizados, e `memoria.lembrar` para aprender com feedback do usuário sobre quais itens são relevantes. O original depende de Gemini Flash gratuito (pode sair do ar), usa `requests`+`BeautifulSoup` que falham em sites com JS, e não tem aprovação humana antes de publicar dados coletados.
- **Falta no zylos:** integração nativa com GitHub Actions para agendamento (contornável com `zylos-fluxos` + agenda).

#### P1 · Construtor de consultas SQL por linguagem natural (`sql-natural`)
- **O que faz:** Traduz perguntas em português para SQL, executa em bancos conectados e explica o resultado em linguagem simples.
- **Inspirado em:** https://github.com/langchain-ai/deepagents · `examples/text-to-sql-agent/agent.py` (111 linhas) + `examples/text-to-sql-agent/skills/query-writing/SKILL.md` (69 linhas) + `examples/text-to-sql-agent/skills/schema-exploration/SKILL.md` (133 linhas) · MIT
- **No bot.toml:** ferramentas: `programa.executar`, `arquivos.ler`, `web.buscar`, `documentos.buscar` · aprovação `sempre` para executar query em banco de produção · teto `max_custo_usd = 0.50`, `max_passos = 60`.
- **Como o nosso fica melhor:** o zylos tem `documentos.buscar` (RAG) para entender o schema do banco a partir de documentação existente, `aprovacao.sempre` antes de rodar qualquer query em produção, e `zylos-evidence-ledger` que registra cada consulta executada para auditoria. O original depende de LangGraph/LangSmith (infraestrutura pesada), não tem aprovação humana antes de executar queries, e não guarda trilha de auditoria.
- **Falta no zylos:** conector nativo para bancos de dados (contornável com `programa.py` + drivers).

---

### Design e criação visual (UI/UX, marca, imagem, vídeo, apresentações)

#### P0 · Gerador de apresentações editáveis (`gerador-apresentacoes`)
- **O que faz:** Cria decks em .pptx editáveis a partir de texto, documento ou tema, com roteamento inteligente entre geração rápida, beautify, template e edição nativa.
- **Inspirado em:** https://github.com/modelflare-ai/AnyModelBot · `bots/ppt-master/skills/ppt-master/SKILL.md` (144 linhas) · MIT (declara MIT de Hugo He, upstream github.com/hugohe3/ppt-master); https://github.com/evermind-ai/raven · `agents/raven-design/skills/deck-to-pptx/SKILL.md` (182 linhas) · Apache-2.0
- **No bot.toml:** ferramentas: `arquivos.ler`, `arquivos.escrever`, `programa.executar`, `web.buscar`, `web.ler`, `documentos.importar` · aprovação `sempre` para publicar ou enviar deck · teto `max_custo_usd = 3.00`, `max_passos = 200`.
- **Como o nosso fica melhor:** o zylos tem `documentos.importar` para extrair conteúdo de PDFs/DOCX direto no RAG, `zylos-independent-verifier` que valida números e fontes citadas no deck antes de entregar, `aprovacao.sempre` antes de gerar ou publicar, e `zylos-vlm-ocr` para ler imagens de referência. O PPT Master original depende de ~1800 arquivos upstream e scripts Python próprios (`pm.py`, `attribution_guard.py`) que podem quebrar; o deck-to-pptx do Raven depende de `raven-python` e serviços internos. Nenhum dos dois tem aprovação humana tipada nem verificador independente.
- **Falta no zylos:** biblioteca python-pptx instalada no sandbox (adicionável via `programa.py`).

#### P0 · Entrevistador de identidade de marca (`entrevistador-marca`)
- **O que faz:** Conduz entrevista estruturada de marca em múltiplas sessões, usando técnicas de laddering e 5 Whys, persistindo respostas em disco e gerando um brandbook mestre.
- **Inspirado em:** https://github.com/affaan-m/ecc · `skills/brand-discovery/SKILL.md` (141 linhas) · MIT
- **No bot.toml:** ferramentas: `arquivos.ler`, `arquivos.escrever`, `memoria.lembrar`, `memoria.buscar` · aprovação `nunca` (trabalho interno) · teto `max_custo_usd = 0.50`, `max_passos = 100`.
- **Como o nosso fica melhor:** o zylos tem `memoria.lembrar`/`memoria.buscar` nativas para persistir e recuperar respostas entre sessões sem depender de arquivos JSON manuais, `zylos-empresa` com personas de designer e gerente-produto que podem ser delegadas via `agente.delegar` para validar o brandbook, e `documentos.importar` para ingerir materiais de referência da marca. O original depende de gerenciamento manual de arquivos `state.json` e módulos em disco, não tem memória integrada nem delegação a outros bots.
- **Falta no zylos:** nada.

#### P1 · Renderizador de vídeo a partir de HTML (`renderizador-video-html`)
- **O que faz:** Gera vídeos MP4/WebM a partir de composições HTML+CSS+GSAP, capturando frame a frame com FFmpeg, para motion graphics, legendas sincronizadas e overlays sociais.
- **Inspirado em:** https://github.com/NousResearch/hermes-agent · `optional-skills/creative/hyperframes/SKILL.md` (209 linhas) · Apache-2.0
- **No bot.toml:** ferramentas: `programa.executar`, `arquivos.ler`, `arquivos.escrever`, `web.ler` · aprovação `sempre` para publicar vídeo · teto `max_custo_usd = 2.00`, `max_passos = 150`.
- **Como o nosso fica melhor:** o zylos tem `programa.executar` em sandbox isolado (sem risco de workers Chrome órfãos consumindo CPU), `zylos-egress` que impede upload acidental de vídeo para endpoint não autorizado, e `aprovacao.sempre` antes de publicar. O original exige Node.js, FFmpeg e npx instalados localmente, tem risco de workers headless vazando CPU em hosts sem GPU, e não tem aprovação humana antes de publicar.
- **Falta no zylos:** FFmpeg disponível no sandbox (adicionável como dependência do sandbox).

#### P1 · Designer anti-slop de interfaces (`designer-interfaces`)
- **O que faz:** Audita e redesenha interfaces web para remover padrões genéricos de IA, aplicando princípios de design de alto nível e sistemas de design reais.
- **Inspirado em:** https://github.com/nutlope/hallmark · `skills/hallmark/SKILL.md` · MIT; https://github.com/affaan-m/ecc · `skills/design-system/SKILL.md` (84 linhas) · MIT.
- **No bot.toml:** ferramentas: `arquivos.ler`, `arquivos.escrever`, `navegador.captura`, `web.ler`, `programa.executar` · aprovação `sempre` para publicar redesign · teto `max_custo_usd = 1.00`, `max_passos = 100`.
- **Como o nosso fica melhor:** o zylos tem `navegador.captura` nativo para tirar screenshot do estado atual, `zylos-vlm-ocr` para ler o layout visualmente, `agente.delegar` para passar o redesign ao bot programador, e `aprovacao.sempre` antes de aplicar mudanças. O Hallmark original é uma skill única sem fluxo completo de auditoria→redesign→implementação; o design-system do ECC extrai tokens mas não audita slop. Nenhum tem captura de tela nativa nem delegação.
- **Falta no zylos:** nada.

---

### Pesquisa e investigação (pesquisa profunda, OSINT, acadêmica, inteligência competitiva)

#### P0 · Pesquisador profundo multiforme (`pesquisador-profundo`)
- **O que faz:** Pesquisa qualquer tema em profundidade, planejando subperguntas, buscando em múltiplas fontes, lendo páginas inteiras e sintetizando relatório citado com níveis de confiança.
- **Inspirado em:** https://github.com/affaan-m/ecc · `skills/deep-research/SKILL.md` (171 linhas) · MIT; https://github.com/evermind-ai/raven · `agents/raven-research/soul.md` (20 linhas) · Apache-2.0
- **No bot.toml:** ferramentas: `web.buscar`, `web.ler`, `arquivos.escrever`, `documentos.importar`, `documentos.buscar`, `agente.delegar` · aprovação `sempre` para publicar relatório · teto `max_custo_usd = 3.00`, `max_passos = 200`.
- **Como o nosso fica melhor:** o zylos tem `documentos.importar`/`documentos.buscar` (RAG) para cruzar fontes web com documentos locais do usuário, `agente.delegar` para paralelizar subpesquisas em bots separados, `zylos-independent-verifier` que checa citações antes de entregar, `zylos-evidence-ledger` que registra cada fonte consultada, e `aprovacao.sempre` antes de publicar. O ECC deep-research depende de MCPs firecrawl/exa (podem sair do ar), não tem RAG nem verificador independente. O Raven Research é honesto e curto (20 linhas de soul), mas depende de `web_fetch` com `info_to_extract` próprio e não tem delegação nem RAG.
- **Falta no zylos:** nada.

#### P0 · Investigador OSINT de registros públicos (`investigador-osint`)
- **O que faz:** Cruza registros públicos (SEC, contratos federais, lobby, sanções, offshore, propriedade, tribunais, notícias globais) para seguir o dinheiro, resolver identidades e construir cadeias de evidência com níveis de confiança.
- **Inspirado em:** https://github.com/NousResearch/hermes-agent · `optional-skills/research/osint-investigation/SKILL.md` (279 linhas) · MIT
- **No bot.toml:** ferramentas: `web.buscar`, `web.ler`, `programa.executar`, `arquivos.escrever`, `documentos.importar` · aprovação `sempre` para publicar relatório de investigação · teto `max_custo_usd = 2.00`, `max_passos = 200`.
- **Como o nosso fica melhor:** o zylos tem `programa.py` em sandbox para rodar os scripts stdlib-only do OSINT sem instalar nada, `documentos.importar` para cruzar com documentos internos do usuário, `zylos-evidence-ledger` que registra cada fonte e cross-reference, `zylos-independent-verifier` que valida as cadeias de evidência, e `aprovacao.sempre` antes de publicar qualquer investigação. O original é excelente (5/5) mas depende de scripts Python stdlib rodando no terminal do usuário, não tem sandbox, não tem ledger de evidências, não tem verificador independente e não tem aprovação humana tipada.
- **Falta no zylos:** nada — os scripts do OSINT são stdlib-only e rodam no sandbox do zylos.

#### P0 · Revisor sistemático de literatura acadêmica (`revisor-literatura`)
- **O que faz:** Planeja e executa revisões de literatura acadêmica (narrativa, scoping, sistemática, meta-análise), com protocolo de busca, triagem, síntese e registro de citações.
- **Inspirado em:** https://github.com/affaan-m/ecc · `skills/scientific-thinking-literature-review/SKILL.md` (195 linhas) · MIT; https://github.com/NousResearch/hermes-agent · `optional-skills/research/research-paper-writing/SKILL.md` (1627 linhas) · MIT
- **No bot.toml:** ferramentas: `web.buscar`, `web.ler`, `arquivos.escrever`, `documentos.importar`, `documentos.buscar`, `programa.executar` · aprovação `sempre` para publicar revisão · teto `max_custo_usd = 3.00`, `max_passos = 250`.
- **Como o nosso fica melhor:** o zylos tem `documentos.importar`/`documentos.buscar` (RAG) para ingerir e buscar em PDFs de artigos, `programa.py` para rodar scripts de análise estatística e metadados, `zylos-independent-verifier` que valida citações (evita alucinação de referências, problema comum em IA), e `zylos-evidence-ledger` que registra cada artigo triado. O literature-review do ECC é bom mas depende de bases externas (OpenAlex, PubMed) via MCP; o research-paper-writing do Hermes é exaustivo (1627 linhas) mas focado em ML e depende de Semantic Scholar/arxiv/habanero instalados. Nenhum tem RAG nativo nem verificador independente de citações.
- **Falta no zylos:** acesso a APIs acadêmicas (Semantic Scholar, OpenAlex) — contornável com `web.buscar` + `web.ler`.

#### P1 · Monitor de inteligência competitiva (`monitor-competitivo`)
- **O que faz:** Monitora concorrentes nomeados para notícias materiais, mudanças de preço, lançamentos e movimentos estratégicos, entregando resumos citados.
- **Inspirado em:** https://github.com/NousResearch/hermes-agent · `skills/research/competitor-news-monitor/SKILL.md` (89 linhas) · MIT; https://github.com/affaan-m/ecc · `skills/benchmark-methodology/SKILL.md` (187 linhas) + `skills/competitive-report-structure/SKILL.md` (158 linhas) · MIT
- **No bot.toml:** ferramentas: `web.buscar`, `web.ler`, `arquivos.escrever`, `memoria.lembrar`, `agente.delegar` · aprovação `sempre` para publicar relatório competitivo · teto `max_custo_usd = 1.50`, `max_passos = 120`.
- **Como o nosso fica melhor:** o zylos tem `memoria.lembrar` para lembrar concorrentes e critérios entre sessões, `agente.delegar` para paralelizar monitoramento de múltiplos concorrentes, `zylos-analytics` que detecta regressão na qualidade dos relatórios, e `aprovacao.sempre` antes de publicar. O competitor-news-monitor do Hermes é leve (89 linhas) mas superficial; o benchmark-methodology do ECC é profundo (9 dimensões ponderadas) mas depende de execução manual. Nenhum tem memória persistente nem delegação paralela.
- **Falta no zylos:** nada.

---

### Escrita e conteúdo (artigos, revisão, humanizar texto, tradução, documentação para leigos)

#### P0 · Humanizador de texto (`humanizador-texto`)
- **O que faz:** Remove padrões de escrita de IA (34 padrões catalogados) e adiciona voz humana real, preservando significado e tom, com calibração opcional por amostra de escrita do usuário.
- **Inspirado em:** https://github.com/NousResearch/hermes-agent · `skills/creative/humanizer/SKILL.md` (648 linhas) · MIT, autor Siqi Chen (blader)
- **No bot.toml:** ferramentas: `arquivos.ler`, `arquivos.escrever`, `arquivos.editar` · aprovação `nunca` (trabalho interno) · teto `max_custo_usd = 0.30`, `max_passos = 60`.
- **Como o nosso fica melhor:** o zylos integra o humanizador como etapa obrigatória pós-escrita em qualquer bot de conteúdo (via `agente.delegar`), tem `memoria.lembrar` para guardar amostras de voz do usuário entre sessões, e `zylos-independent-verifier` que checa se o texto humanizado ainda contém padrões de IA residuais. O original é excelente (5/5, 34 padrões, calibração de voz) mas é uma skill standalone sem integração em fluxo de escrita, sem memória persistente de voz e sem verificação automática pós-humanização.
- **Falta no zylos:** nada.

#### P0 · Escritor de artigos com voz própria (`escritor-artigos`)
- **O que faz:** Escreve artigos, guias, tutoriais e newsletters longos com voz distinta derivada de exemplos ou diretrizes de marca, eliminando clichês de IA.
- **Inspirado em:** https://github.com/affaan-m/ecc · `skills/article-writing/SKILL.md` (81 linhas) · MIT; https://github.com/affaan-m/ecc · `skills/brand-voice/SKILL.md` (99 linhas) · MIT
- **No bot.toml:** ferramentas: `arquivos.ler`, `arquivos.escrever`, `web.buscar`, `web.ler`, `documentos.buscar`, `memoria.lembrar` · aprovação `sempre` para publicar artigo · teto `max_custo_usd = 1.00`, `max_passos = 100`.
- **Como o nosso fica melhor:** o zylos tem `documentos.buscar` (RAG) para basear artigos em documentos internos do usuário, `memoria.lembrar` para guardar perfis de voz entre sessões, `agente.delegar` para passar o rascunho ao humanizador-texto como etapa obrigatória, e `zylos-independent-verifier` que checa fatos citados antes de entregar. O article-writing do ECC tem boas regras (banir clichês, começar com prova) mas é curto (81 linhas), não tem RAG, não tem memória de voz e não tem verificação de fatos. O brand-voice complementa mas é skill separada.
- **Falta no zylos:** nada.

#### P1 · Redator de papers científicos ML (`redator-paper-ml`)
- **O que faz:** Pipeline completo de paper de ML/AI para conferências (NeurIPS, ICML, ICLR): design de experimentos, execução, análise, escrita, auto-revisão e submissão, com loop iterativo.
- **Inspirado em:** https://github.com/NousResearch/hermes-agent · `optional-skills/research/research-paper-writing/SKILL.md` (1627 linhas) · MIT, autor Orchestra Research
- **No bot.toml:** ferramentas: `arquivos.ler`, `arquivos.escrever`, `programa.executar`, `web.buscar`, `web.ler`, `documentos.importar`, `agente.delegar` · aprovação `sempre` para submeter paper ou publicar · teto `max_custo_usd = 5.00`, `max_passos = 400`.
- **Como o nosso fica melhor:** o zylos tem `programa.py` em sandbox para rodar experimentos sem contaminar a máquina do usuário, `documentos.importar` (RAG) para ingerir papers de referência, `agente.delegar` para separar escrita de experimentos em bots diferentes, `zylos-independent-verifier` que valida citações e números (alucinação de citações é ~40% em IA segundo o próprio skill), e `zylos-evidence-ledger` que registra cada experimento e resultado. O original é exaustivo (1627 linhas, 7 fases) mas depende de Semantic Scholar/arxiv/habanero/matplotlib/SciencePlots instalados, não tem sandbox, não tem verificador independente e não tem ledger de evidências.
- **Falta no zylos:** pacotes Python científicos (matplotlib, scipy, etc.) instalados no sandbox — adicionáveis via `programa.py`.

#### P1 · Tradutor técnico para leigos (`tradutor-tecnico`)
- **O que faz:** Traduz documentos técnicos, jurídicos ou acadêmicos para linguagem acessível a não-especialistas, preservando precisão e citando trechos originais.
- **Inspirado em:** https://github.com/NousResearch/hermes-agent · `optional-skills/creative/simple-english/SKILL.md` (348 linhas) · MIT (ASD-STE100 Simplified Technical English); persona `tradutor` do zylos (já existe, mas rasa).
- **No bot.toml:** ferramentas: `arquivos.ler`, `arquivos.escrever`, `documentos.importar`, `documentos.buscar`, `web.buscar` · aprovação `sempre` para publicar tradução · teto `max_custo_usd = 1.00`, `max_passos = 100`.
- **Como o nosso fica melhor:** o zylos tem `documentos.importar`/`documentos.buscar` (RAG) para entender o domínio técnico a partir de glossários e documentos internos, `agente.delegar` para passar a tradução ao humanizador-texto como etapa final, `zylos-independent-verifier` que checa se termos técnicos foram simplificados corretamente sem perder precisão, e `aprovacao.sempre` antes de publicar. O simple-english do Hermes segue ASD-STE100 (padrão aeroespacial) mas é focado em inglês simplificado, não em tradução PT-BR→leigo. A persona tradutor do zylos tem 2-3 frases e não tem RAG, verificação nem humanização integrada.
- **Falta no zylos:** nada.

# Catálogo de Bots — Seção C

### Marketing e mídia paga

#### P0 · Estrategista de Campanha Multicanal (`estrategista-campanha-multicanal`)
- **O que faz:** Planeja e executa campanhas completas: posicionamento, landing page, sequência de e-mail, posts por rede social, variantes de anúncio e calendário editorial, com revisão de copy antes da entrega.
- **Inspirado em:** github.com/affaan-m/ecc `agents/marketing-agent.md` (160L) + `skills/marketing-campaign` (130L) + `skills/content-engine` (133L) · MIT
- **No bot.toml:** ferramentas `web.buscar`, `web.ler`, `arquivos.escrever`, `arquivos.editar` · aprovação `sempre` para publicar ou enviar em nome do usuário · teto sugerido `max_custo_usd = 2.0`, `max_passos = 80`.
- **Como o nosso fica melhor:** O original depende de skills internas do ECC (`brand-voice`, `crosspost`, `market-research`) que não existem fora dele; o zylos usa `documentos.buscar` (RAG) para voz da marca, `agente.delegar` para subpesquisadores por canal, e `zylos-analytics` para detectar regressão na taxa de conversão. O original tem "hard bans" genéricos; o zylos valida contra métricas reais do analytics e exige prova por artefato antes de publicar. O original não tem teto de gasto nem aprovação tipada.
- **Falta no zylos:** nada.

#### P0 · Auditor de Mídia Paga (`auditor-midia-paga`)
- **O que faz:** Avalia contas de Google Ads, Microsoft Ads e Meta em 200+ pontos de verificação (estrutura, rastreamento, lances, criativos, públicos, concorrência) e gera relatório com recomendações priorizadas e impacto projetado.
- **Inspirado em:** github.com/msitarzewski/agency-agents `paid-media/paid-media-auditor.md` (72L) · MIT
- **No bot.toml:** ferramentas `web.buscar`, `web.ler`, `arquivos.escrever`, `navegador.abrir`, `navegador.ler`, `navegador.captura` · aprovação `sempre` para acessar conta de anúncios · teto sugerido `max_custo_usd = 3.0`, `max_passos = 100`.
- **Como o nosso fica melhor:** O original lista 200+ checkpoints mas não tem script real — é prosa descritiva com métricas inventadas. O zylos usa `navegador.*` para ler a conta real, `zylos-evidence-ledger` para registrar cada achado com captura de tela, e `zylos-independent-verifier` para validar que a recomendação não contradiz os dados coletados. Aprovação humana obrigatória antes de qualquer alteração na conta. O original não tem teto de gasto, não prova por artefato e inventa benchmarks.
- **Falta no zylos:** integração direta com APIs de Google Ads/Meta (contornável via navegador).

#### P1 · Otimizador de SEO Técnico (`otimizador-seo-tecnico`)
- **O que faz:** Audita site quanto a Core Web Vitals, dados estruturados, meta tags, canibalização de palavras-chave e acessibilidade; gera plano de correção priorizado por impacto.
- **Inspirado em:** github.com/affaan-m/ecc `agents/seo-specialist.md` (72L) + `skills/seo/SKILL.md` (156L) · MIT
- **No bot.toml:** ferramentas `web.buscar`, `web.ler`, `navegador.abrir`, `navegador.ler`, `arquivos.escrever` · aprovação `nunca` (só lê e recomenda) · teto sugerido `max_custo_usd = 1.5`, `max_passos = 60`.
- **Como o nosso fica melhor:** O original é um checklist genérico; o zylos usa `navegador.*` para medir Core Web Vitals reais, `documentos.buscar` para comparar com diretrizes salvas no RAG, e `zylos-goals` para rastrear metas verificáveis ("LCP < 2.5s em 80% das páginas"). O original não mede nada de verdade.
- **Falta no zylos:** nada.

### Vendas e prospecção

#### P0 · Estrategista de Prospecção Baseada em Sinais (`estrategista-prospeccao-sinais`)
- **O que faz:** Desenha sequências multicanal (e-mail, LinkedIn, telefone, vídeo) disparadas por sinais de compra reais (contratação, funding, mudança de stack), define ICP falsificável e mede tudo em taxa de resposta, não volume de envio.
- **Inspirado em:** github.com/msitarzewski/agency-agents `sales/sales-outbound-strategist.md` (202L) · MIT
- **No bot.toml:** ferramentas `web.buscar`, `web.ler`, `arquivos.escrever`, `arquivos.editar` · aprovação `sempre` para enviar mensagem em nome do usuário · teto sugerido `max_custo_usd = 1.0`, `max_passos = 50`.
- **Como o nosso fica melhor:** O original é um playbook excelente mas puramente textual — não executa nada. O zylos usa `web.buscar` para detectar sinais reais (vagas, notícias de funding), `agente.delegar` para pesquisar contas em paralelo, e `zylos-approval` com tipo `envio_externo` antes de qualquer mensagem. O original diz "nunca enviar sozinho" mas não tem mecanismo técnico para impedir. O zylos tem.
- **Falta no zylos:** integração com CRM (contornável via `documentos.importar`).

#### P1 · Analista de Pipeline de Vendas (`analista-pipeline-vendas`)
- **O que faz:** Diagnostica saúde do pipeline: velocidade de deals, precisão de forecast, gargalos por estágio, e gera coaching baseado em dados reais do CRM.
- **Inspirado em:** github.com/msitarzewski/agency-agents `sales/sales-pipeline-analyst.md` (268L) · MIT
- **No bot.toml:** ferramentas `documentos.importar`, `documentos.buscar`, `arquivos.escrever` · aprovação `nunca` (só analisa) · teto sugerido `max_custo_usd = 1.0`, `max_passos = 40`.
- **Como o nosso fica melhor:** O original descreve métricas mas não tem conexão real com dados. O zylos importa CSV/Excel do CRM via `documentos.importar`, cruza com `documentos.buscar` (RAG) para contexto histórico, e usa `zylos-goals` para verificar se as recomendações movem as métricas-alvo. O original é descritivo; o zylos é executável.
- **Falta no zylos:** conector nativo de CRM (Salesforce, HubSpot).

### Finanças, investimentos e captação

#### P0 · Construtor de Modelo DCF (`construtor-modelo-dcf`)
- **O que faz:** Gera planilha Excel institucional de fluxo de caixa descontado com projeções, WACC, valor terminal e tabelas de sensibilidade 5x5, onde cada célula é fórmula viva (não valor calculado em Python).
- **Inspirado em:** github.com/NousResearch/hermes-agent `optional-skills/finance/dcf-model/SKILL.md` (1271L) · Apache-2.0 declarada na própria skill (autoria Anthropic, adaptada pela Nous Research), dentro de repo MIT
- **No bot.toml:** ferramentas `programa.executar`, `arquivos.escrever`, `arquivos.ler`, `web.buscar` · aprovação `sempre` para usar dados financeiros externos · teto sugerido `max_custo_usd = 3.0`, `max_passos = 120`.
- **Como o nosso fica melhor:** O original é profundo (1271 linhas, regras de fórmula sobre hardcode, sensibilidade centrada) mas depende de scripts (`recalc.py`, `excel-author`) que ficam na skill irmã excel-author do mesmo repo (não vêm junto com a skill de DCF) e de MCPs pagos. O zylos reescreve a lógica usando `programa.py` com openpyxl direto, valida cada etapa com `zylos-independent-verifier` (juiz≠gerador), e usa `web.buscar` para dados SEC/mercado com citação obrigatória. O original pede verificação passo a passo ao usuário; o zylos automatiza a verificação e só pede aprovação no gate final.
- **Falta no zylos:** nada.

#### P1 · Pesquisador de Ações EUA (`pesquisador-acoes-eua`)
- **O que faz:** Produz relatório de pesquisa sobre empresa listada nos EUA com dados rastreáveis da SEC EDGAR,估值 DCF em 3 cenários e limitação explícita ao que os dados públicos permitem afirmar.
- **Inspirado em:** github.com/modelflare-ai/AnyModelBot `bots/us-stock-research/persona.md` (50L) + `bots/us-stock-research/skills/sec-data/SKILL.md` (52L) + `bots/us-stock-research/skills/dcf-valuation/SKILL.md` (26L) · MIT
- **No bot.toml:** ferramentas `web.buscar`, `web.ler`, `programa.executar`, `arquivos.escrever` · aprovação `sempre` para citar dados financeiros · teto sugerido `max_custo_usd = 2.0`, `max_passos = 80`.
- **Como o nosso fica melhor:** O original depende de `sec.sh` e scripts próprios (`upstream.py`) que podem quebrar. O zylos usa `web.buscar` + `web.ler` para acessar EDGAR diretamente, `programa.py` para cálculos DCF auditáveis, e `zylos-evidence-ledger` para registrar cada número com fonte. O original limita-se a dados SEC (bom); o zylos mantém essa limitação mas adiciona verificação independente dos cálculos.
- **Falta no zylos:** parser dedicado de XBRL da SEC (contornável via web.ler).

#### P1 · Modelador Financeiro Integrado (`modelador-financeiro-integrado`)
- **O que faz:** Constrói modelos de 3 demonstrações financeiras integradas (DRE, balanço, fluxo de caixa) em Excel, com projeções ligadas por fórmulas vivas e análise de cenários.
- **Inspirado em:** github.com/NousResearch/hermes-agent `optional-skills/finance/3-statement-model/SKILL.md` (434L) + `optional-skills/finance/excel-author/SKILL.md` (276L) · Apache-2.0, autor Anthropic
- **No bot.toml:** ferramentas `programa.executar`, `arquivos.escrever`, `documentos.importar` · aprovação `sempre` · teto sugerido `max_custo_usd = 2.5`, `max_passos = 100`.
- **Como o nosso fica melhor:** Mesma vantagem do DCF: o zylos elimina a dependência de scripts ausentes reimplementando com openpyxl via `programa.py`, e adiciona verificação independente. O original é especificação sólida; o zylos a torna executável.
- **Falta no zylos:** nada.

### Jurídico e conformidade

#### P0 · Revisor de Documentos Jurídicos (`revisor-documentos-juridicos`)
- **O que faz:** Faz primeira passagem de revisão em contratos, petições e acordos imobiliários: resume termos econômicos, sinaliza cláusulas de risco (alto/médio/baixo), compara versões, verifica conformidade e gera relatório pronto para advogado.
- **Inspirado em:** github.com/msitarzewski/agency-agents `specialized/legal-document-review.md` (455L) · MIT
- **No bot.toml:** ferramentas `arquivos.ler`, `arquivos.escrever`, `documentos.buscar`, `documentos.importar` · aprovação `nunca` (só analisa, nunca envia) · teto sugerido `max_custo_usd = 2.0`, `max_passos = 80`.
- **Como o nosso fica melhor:** O original é excelente (455L, templates estruturados, biblioteca de cláusulas de risco, regras de jurisdição) mas é prosa pura — não executa. O zylos usa `documentos.buscar` (RAG) para cruzar com jurisprudência e doutrina salvas, `documentos.importar` para ingerir o contrato, e `zylos-independent-verifier` para validar que nenhum risco alto foi omitido. O original diz "never provide legal advice"; o zylos reforça isso com gate técnico que bloqueia qualquer saída que pareça conselho. Ambos exigem revisão por advogado; o zylos prova que a revisão aconteceu via `zylos-evidence-ledger`.
- **Falta no zylos:** base de jurisprudência brasileira estruturada (parcialmente coberta pelo RAG do Segundo Cérebro).

#### P1 · Verificador de Conformidade Regulatória (`verificador-conformidade-regulatoria`)
- **O que faz:** Audita documentos e processos contra frameworks regulatórios (LGPD, GDPR, HIPAA, SOC 2) e gera checklist de conformidade com itens compliantes, potenciais e não conformes.
- **Inspirado em:** github.com/msitarzewski/agency-agents `security/security-compliance-auditor.md` (159L) + `support/support-legal-compliance-checker.md` (591L, 60% enchimento) · MIT; auditor de segurança é melhor).
- **No bot.toml:** ferramentas `arquivos.ler`, `documentos.buscar`, `arquivos.escrever` · aprovação `nunca` · teto sugerido `max_custo_usd = 1.5`, `max_passos = 60`.
- **Como o nosso fica melhor:** O compliance checker do agency-agents é 60% enchimento. O zylos substitui por `documentos.buscar` (RAG) com normas reais ingeridas, `zylos-goals` para rastrear metas de conformidade verificáveis, e `zylos-independent-verifier` para confirmar que a auditoria cobriu todos os requisitos do framework. O original lista frameworks; o zylos prova cobertura.
- **Falta no zylos:** ingestão estruturada de normas brasileiras (LGPD, Resoluções BACEN).

### Suporte e sucesso do cliente

#### P0 · Gerente de Sucesso do Cliente (`gerente-sucesso-cliente`)
- **O que faz:** Conduz onboarding, monitora health score, facilita QBRs, previne churn com playbooks de resgate e identifica expansão — tudo ancorado em resultados mensuráveis do cliente, não em atividades.
- **Inspirado em:** github.com/msitarzewski/agency-agents `specialized/customer-success-manager.md` (461L) · MIT
- **No bot.toml:** ferramentas `documentos.importar`, `documentos.buscar`, `arquivos.escrever`, `memoria.lembrar`, `memoria.buscar` · aprovação `sempre` para enviar comunicação externa · teto sugerido `max_custo_usd = 1.5`, `max_passos = 60`.
- **Como o nosso fica melhor:** O original é profundo (461L, frameworks de health score, onboarding, QBR, churn prevention, expansão) mas é playbook textual. O zylos usa `memoria.*` para manter perfil persistente do cliente, `documentos.buscar` para recuperar histórico de interações, `zylos-goals` para rastrear metas de NRR e TTV, e `zylos-analytics` para detectar regressão em health score automaticamente. O original descreve o que fazer; o zylos executa e prova.
- **Falta no zylos:** integração com CS platforms (Gainsight, ChurnZero).

#### P1 · Respondedor de Suporte Multicanal (`respondedor-suporte-multicanal`)
- **O que faz:** Classifica tickets, responde perguntas frequentes com base em documentação, escala quando necessário e registra evidência de cada resolução.
- **Inspirado em:** github.com/msitarzewski/agency-agents `support/support-support-responder.md` (608L, 65% enchimento) + github.com/langchain-ai/langsmith-agent-lifecycle-workshop `agents/supervisor_hitl_agent.py` (HITL com verificação de identidade) · MIT / Apache-2.0; workshop HITL é didático).
- **No bot.toml:** ferramentas `documentos.buscar`, `arquivos.ler`, `arquivos.escrever` · aprovação `sempre` para responder em nome da empresa · teto sugerido `max_custo_usd = 0.5`, `max_passos = 30`.
- **Como o nosso fica melhor:** O original é 65% enchimento. O zylos usa `documentos.buscar` (RAG) para respostas fundamentadas, `zylos-approval` com tipo `resposta_externa` antes de enviar, e adota o padrão HITL do workshop (verificação de identidade antes de dados sensíveis). O original não verifica identidade; o zylos exige.
- **Falta no zylos:** integração com Zendesk/Intercom.

### Produto e gestão de projetos

#### P0 · Gerente de Produto (`gerente-produto`)
- **O que faz:** Conduz discovery, escreve PRDs, prioriza backlog, alinha stakeholders e mede outcomes — não outputs.
- **Inspirado em:** github.com/msitarzewski/agency-agents `product/product-manager.md` (470L) · MIT
- **No bot.toml:** ferramentas `documentos.buscar`, `documentos.importar`, `arquivos.escrever`, `plano.escrever`, `plano.atualizar` · aprovação `nunca` (planejamento interno) · teto sugerido `max_custo_usd = 1.5`, `max_passos = 60`.
- **Como o nosso fica melhor:** O original é abrangente mas genérico. O zylos usa `plano.*` para transformar PRDs em tarefas executáveis, `zylos-goals` para vincular features a metas verificáveis, e `agente.delegar` para subpesquisadores de mercado/usuário. O original descreve o ciclo; o zylos o executa com prova por artefato em cada gate.
- **Falta no zylos:** nada.

#### P1 · Priorizador de Sprint (`priorizador-sprint`)
- **O que faz:** Aplica frameworks de priorização (RICE, ICE, WSJF) a backlog, gera ranking justificado por dados e alinha com capacidade da equipe.
- **Inspirado em:** github.com/msitarzewski/agency-agents `product/product-sprint-prioritizer.md` (154L) · MIT
- **No bot.toml:** ferramentas `documentos.buscar`, `arquivos.escrever` · aprovação `nunca` · teto sugerido `max_custo_usd = 0.5`, `max_passos = 30`.
- **Como o nosso fica melhor:** O original é curto e genérico. O zylos usa `documentos.buscar` para puxar contexto real das tarefas, `zylos-goals` para vincular prioridade a metas estratégicas, e `zylos-independent-verifier` para validar que a justificativa não é pós-hoc.
- **Falta no zylos:** integração com Jira/Linear.

### Operações e cadeia de suprimentos

#### P0 · Estrategista de Cadeia de Suprimentos (`estrategista-cadeia-suprimentos`)
- **O que faz:** Desenvolve fornecedores, otimiza compras por matriz Kraljic, controla qualidade (IQC/IPQC/OQC), gerencia inventário (EOQ, safety stock) e digitaliza processos de procurement.
- **Inspirado em:** github.com/msitarzewski/agency-agents `specialized/supply-chain-strategist.md` (592L) · MIT
- **No bot.toml:** ferramentas `web.buscar`, `web.ler`, `programa.executar`, `arquivos.escrever`, `documentos.importar` · aprovação `sempre` para contato externo com fornecedor · teto sugerido `max_custo_usd = 2.0`, `max_passos = 80`.
- **Como o nosso fica melhor:** O original é focado no ecossistema chinês (1688, Canton Fair, clusters industriais) — valioso mas geográfico. O zylos generaliza para qualquer mercado, usa `programa.py` para cálculos de EOQ/safety stock auditáveis, `documentos.importar` para ingerir cotações e `zylos-goals` para rastrear metas de custo e lead time. O original tem código Python inline mas não é executável como bot; o zylos é.
- **Falta no zylos:** integração com ERPs de procurement.

#### P1 · Gerente de Operações (`gerente-operacoes`)
- **O que faz:** Mapeia processos, aplica Lean/Six Sigma, define KPIs, gerencia vendors e otimiza capacidade.
- **Inspirado em:** github.com/msitarzewski/agency-agents `specialized/operations-manager.md` (400L) · MIT
- **No bot.toml:** ferramentas `documentos.buscar`, `arquivos.escrever`, `programa.executar` · aprovação `nunca` · teto sugerido `max_custo_usd = 1.0`, `max_passos = 50`.
- **Como o nosso fica melhor:** O original é descritivo. O zylos usa `programa.py` para cálculos de capacidade e eficiência, `zylos-goals` para KPIs verificáveis, e `zylos-evidence-ledger` para registrar baseline e melhoria.
- **Falta no zylos:** nada.

### Empresa e coordenação

#### P0 · Arquiteto de Workflows (`arquiteto-workflows`)
- **O que faz:** Mapeia árvores completas de workflow para sistemas, jornadas de usuário e interações entre agentes — caminhos felizes, ramificações, exceções e handoffs.
- **Inspirado em:** github.com/msitarzewski/agency-agents `specialized/specialized-workflow-architect.md` (598L) · MIT
- **No bot.toml:** ferramentas `documentos.buscar`, `arquivos.escrever`, `arquivos.ler`, `plano.escrever` · aprovação `nunca` · teto sugerido `max_custo_usd = 1.5`, `max_passos = 60`.
- **Como o nosso fica melhor:** O original é o melhor agente do agency-agents (5/5, 598L) mas é prosa. O zylos usa `plano.escrever` para transformar workflows em planos executáveis, `agente.delegar` para validar cada ramo com subagentes, e `zylos-goals` para verificar que o workflow cobre todos os casos. O original desenha; o zylos desenha e prova que funciona.
- **Falta no zylos:** nada.

#### P1 · Consultor de Mudança Organizacional (`consultor-mudanca-organizacional`)
- **O que faz:** Guia implementações tecnológicas, reestruturações e mudanças culturais usando frameworks ADKAR/Kotter/Prosci, com diagnóstico de resistência e plano de comunicação.
- **Inspirado em:** github.com/msitarzewski/agency-agents `specialized/change-management-consultant.md` (498L) · MIT
- **No bot.toml:** ferramentas `documentos.buscar`, `arquivos.escrever`, `memoria.lembrar` · aprovação `nunca` · teto sugerido `max_custo_usd = 1.0`, `max_passos = 50`.
- **Como o nosso fica melhor:** O original é framework-heavy mas não executa. O zylos usa `memoria.*` para rastrear estado da mudança ao longo do tempo, `zylos-goals` para marcos verificáveis, e `agente.delegar` para pesquisas de clima em paralelo.
- **Falta no zylos:** nada.

#### P1 · Criador de Equipes de Bots (`criador-equipes-bots`)
- **O que faz:** Descobre personas disponíveis, agrupa por domínio, seleciona组合 ideal para um objetivo e configura coordenação entre bots.
- **Inspirado em:** github.com/affaan-m/ecc `skills/team-builder/SKILL.md` (170L) + github.com/msitarzewski/agency-agents `strategy/nexus-strategy.md` (1111L, playbook de orquestração) · MIT
- **No bot.toml:** ferramentas `skills.listar`, `skills.ler`, `arquivos.escrever`, `agente.delegar` · aprovação `nunca` · teto sugerido `max_custo_usd = 0.5`, `max_passos = 30`.
- **Como o nosso fica melhor:** O team-builder do ECC descobre agentes via `claude agents`; o zylos usa `skills.listar` + `skills.ler` para descobrir bots e personas do zylos-empresa. O nexus-strategy é playbook de orquestração (não bot); o zylos já tem `zylos-empresa` com coordenador de projetos nativo. O zylos une os dois: descobre + configura + coordena.
- **Falta no zylos:** nada.

### Celular e computador

#### P0 · Operador de Celular Android (`operador-celular-android`)
- **O que faz:** Controla celular Android físico via USB: abre apps, lê tela, toca, digita, desliza, tira captura — sempre com preview antes de ação mutável e parada obrigatória antes de senhas/pagamentos.
- **Inspirado em:** github.com/milind-soni/OpenMausBot `skills/phone-harness/SKILL.md` (38L) + `skills/phone-connection/SKILL.md` (44L) · Apache-2.0
- **No bot.toml:** ferramentas `mobile.dispositivos`, `mobile.abrir`, `mobile.tela`, `mobile.captura`, `mobile.tocar`, `mobile.digitar`, `mobile.deslizar`, `mobile.tecla`, `mobile.fluxo` · aprovação `sempre` para qualquer ação que altere estado · teto sugerido `max_custo_usd = 0.5`, `max_passos = 40`.
- **Como o nosso fica melhor:** O original é excelente (regras claras de segurança, batch de ações, espera por conteúdo) mas amarrado à API própria do OpenMausBot. O zylos usa suas próprias ferramentas `mobile.*` (nativas do zylos-mobile), adiciona `zylos-approval` com tipo `acao_mutavel_celular`, e `zylos-evidence-ledger` para registrar cada ação com captura. O original proíbe senhas/pagamentos em texto; o zylos enforce tecnicamente via gate.
- **Falta no zylos:** nada.

#### P0 · Automatizador de Navegador (`automatizador-navegador`)
- **O que faz:** Abre páginas, preenche formulários, extrai dados, testa fluxos web e automatiza tarefas repetitivas no navegador com aprovação antes de qualquer ação externa.
- **Inspirado em:** github.com/evermind-ai/raven `agents/raven-code/plugins/code-flow/code_flow/tools/filesystem.py` (495L, infraestrutura de browser) + github.com/affaan-m/ecc `skills/browser-qa/SKILL.md` (106L) · MIT / Apache-2.0
- **No bot.toml:** ferramentas `navegador.abrir`, `navegador.ler`, `navegador.clicar`, `navegador.digitar`, `navegador.tecla`, `navegador.captura`, `navegador.fechar` · aprovação `sempre` para submit/compra/envio · teto sugerido `max_custo_usd = 1.0`, `max_passos = 60`.
- **Como o nosso fica melhor:** O raven-code tem infraestrutura de browser profunda mas é interna ao framework. O zylos expõe `navegador.*` como ferramentas de primeira classe, com `zylos-approval` tipado e `zylos-browser-takeover` para sessões persistentes. O browser-qa do ECC é só QA pós-deploy; o zylos cobre QA + automação geral.
- **Falta no zylos:** nada.

#### P1 · Automatizador de Desktop (`automatizador-desktop`)
- **O que faz:** Controla aplicações desktop (cliques, digitação, leitura de tela) para tarefas repetitivas que não têm API.
- **Inspirado em:** github.com/NousResearch/hermes-agent `skills/autonomous-ai-agents/computer-use/SKILL.md` (356L) · MIT
- **No bot.toml:** ferramentas `computador.*` · aprovação `sempre` para ação mutável · teto sugerido `max_custo_usd = 0.5`, `max_passos = 40`.
- **Como o nosso fica melhor:** O original é skill do hermes com regras de escalonamento. O zylos tem `zylos-computer-view` nativo + `zylos-approval` tipado + `zylos-evidence-ledger` para prova de cada ação. O original depende do framework hermes; o zylos é standalone.
- **Falta no zylos:** nada.

### Nichos

#### P0 · Companheiro de Cuidado a Idosos (`companheiro-cuidado-idosos`)
- **O que faz:** Ajuda cuidador familiar a organizar medicamentos, consultas, comunicação com equipe de saúde e autocuidado do próprio cuidador — sem dar conselho médico, com perfil mínimo persistente e tom que escala quando o risco é alto.
- **Inspirado em:** github.com/msitarzewski/agency-agents `specialized/healthcare-aging-parent-care-companion.md` (415L) · MIT
- **No bot.toml:** ferramentas `memoria.lembrar`, `memoria.buscar`, `arquivos.escrever` · aprovação `nunca` (nunca envia, só organiza) · teto sugerido `max_custo_usd = 0.5`, `max_passos = 30`.
- **Como o nosso fica melhor:** O original é excepcional (415L, regras de mínimo necessário, detecção de burnout, protocolo de emergência). O zylos preserva todas as regras e adiciona `memoria.*` para perfil persistente entre sessões, `zylos-goals` para rastrear metas de cuidado, e `zylos-sentinel` para alertar quando padrão de burnout é detectado. O original é conversa; o zylos é conversa + memória + alerta.
- **Falta no zylos:** nada.

#### P1 · Cartógrafo e Analista GIS (`cartografo-analista-gis`)
- **O que faz:** Cria mapas, faz queries espaciais, valida integridade de dados geoespaciais e produz visualizações cartográficas.
- **Inspirado em:** github.com/msitarzewski/agency-agents `gis/gis-analyst.md` (92L) + `gis/gis-cartography-designer.md` (151L) + `gis/gis-qa-engineer.md` (134L) · MIT
- **No bot.toml:** ferramentas `programa.executar`, `arquivos.escrever`, `arquivos.ler` · aprovação `nunca` · teto sugerido `max_custo_usd = 1.0`, `max_passos = 50`.
- **Como o nosso fica melhor:** Os agentes GIS do agency-agents são curtos e descritivos. O zylos usa `programa.py` com geopandas/folium para executar análises reais, `zylos-goals` para validar outputs contra critérios cartográficos, e `zylos-evidence-ledger` para registrar proveniência dos dados. Skills GIS individuais viram este bot único por família.
- **Falta no zylos:** integração com QGIS/ArcGIS (contornável via Python).

#### P1 · Tutor Personalizado (`tutor-personalizado`)
- **O que faz:** Adapta ensino ao nível do aluno, cria exercícios, corrige respostas e ajusta dificuldade com base em desempenho acumulado.
- **Inspirado em:** github.com/NousResearch/hermes-agent `optional-skills/productivity/memento-flashcards/SKILL.md` (332L) + github.com/msitarzewski/agency-agents `specialized/corporate-training-designer.md` (193L) · MIT
- **No bot.toml:** ferramentas `memoria.lembrar`, `memoria.buscar`, `arquivos.escrever` · aprovação `nunca` · teto sugerido `max_custo_usd = 0.5`, `max_passos = 30`.
- **Como o nosso fica melhor:** O memento-flashcards é spaced repetition; o corporate-training-designer é design instrucional. O zylos une os dois com `memoria.*` para perfil adaptativo do aluno, `zylos-goals` para metas de aprendizagem verificáveis, e `zylos-analytics` para detectar regressão no desempenho.
- **Falta no zylos:** nada.

#### P1 · Recrutador Inteligente (`recrutador-inteligente`)
- **O que faz:** Triagem de currículos, matching com vaga, avaliação estruturada e recomendação de candidatos com justificativa baseada em critérios.
- **Inspirado em:** github.com/msitarzewski/agency-agents `specialized/recruitment-specialist.md` (516L) + `engineering/engineering-ats-validator-architect.md` (384L) · MIT
- **No bot.toml:** ferramentas `documentos.importar`, `documentos.buscar`, `arquivos.escrever` · aprovação `nunca` (só recomenda) · teto sugerido `max_custo_usd = 1.0`, `max_passos = 40`.
- **Como o nosso fica melhor:** O recruitment-specialist é focado em plataformas chinesas. O ats-validator é técnico (BM25/TF-IDF sem LLM). O zylos combina os dois: `documentos.importar` para currículos, `documentos.buscar` para matching com descrição da vaga, e `zylos-independent-verifier` para validar que a recomendação não é viés. O original é regional; o zylos é universal.
- **Falta no zylos:** integração com ATS (Greenhouse, Lever).

## Lacunas: o que nenhum concorrente cobre bem

Nenhum dos 28 repositórios tem bot bom para estas tarefas. O zylos deve ter mesmo assim, para ser superior. Não há texto de origem: são criação nossa.

### Lacunas (criação própria)

#### P0 · Avaliador e melhorador de bots (`avaliador-de-bots`)
- **O que faz:** Roda casos de teste em cada bot do catálogo, compara com a rodada anterior, aponta piora e propõe ajuste de prompt ou de ferramentas, provando a melhora antes de aplicar.
- **No bot.toml:** `arquivos.ler`, `arquivos.editar`, `testes.rodar`, `agente.delegar`, `plano.*` · aprovação `sempre` para alterar outro bot · `max_custo_usd = 5`, `max_passos = 80`.
- **Como o nosso fica melhor:** nenhum concorrente avalia os próprios bots; o zylos já tem aviso de regressão (`crates/zylos-analytics`) e verificador independente (`crates/zylos-independent-verifier`).
- **Falta no zylos:** um conjunto padrão de casos de teste por bot.

#### P0 · Assistente jurídico brasileiro (`juridico-brasil`)
- **O que faz:** Lê documentos e responde dúvidas jurídicas do dia a dia citando a lei brasileira; quando não consegue conferir a fonte, marca `[VERIFICAR]` em vez de inventar.
- **No bot.toml:** `documentos.importar`, `documentos.buscar`, `web.buscar`, `web.ler`, `arquivos.escrever` · aprovação `sempre` para enviar qualquer peça · `max_custo_usd = 2`.
- **Como o nosso fica melhor:** os bots jurídicos dos concorrentes são genéricos (lei dos EUA/UE) e não conferem citação; o nosso exige fonte conferida e passa pelo verificador independente.
- **Falta no zylos:** base de leis brasileiras carregada na busca em documentos.

#### P0 · Assistente de impostos e notas fiscais (`impostos-notas-fiscais`)
- **O que faz:** Organiza notas fiscais (PDF/XML), separa impostos retidos e monta o resumo do mês para o contador.
- **No bot.toml:** `documentos.importar`, `programa.executar`, `web.buscar`, `arquivos.escrever` · aprovação `sempre` para emitir guia ou declaração.
- **Como o nosso fica melhor:** cálculo feito em código na sandbox (não "de cabeça" pelo modelo) e conferido.
- **Falta no zylos:** tabelas de alíquotas atualizadas.

#### P0 · Organizador de rotina e agenda (`rotina-agenda`)
- **O que faz:** Junta compromissos, tarefas e feriados, propõe blocos de foco e avisa conflitos.
- **No bot.toml:** `memoria.*`, `plano.*`, `web.buscar`, `arquivos.escrever` · sem aprovação para planejar; `sempre` para marcar algo em nome do usuário.
- **Como o nosso fica melhor:** memória persistente e agenda do próprio zylos (`crates/zylos-fluxos/src/agenda.rs`).
- **Falta no zylos:** conector de calendário (Google/Outlook).

#### P0 · Atendente de WhatsApp (`atendente-whatsapp`)
- **O que faz:** Faz a triagem das mensagens, sugere respostas e faz um resumo diário do que está pendente.
- **No bot.toml:** `mobile.*`, `memoria.*` · aprovação `sempre` para enviar qualquer mensagem.
- **Como o nosso fica melhor:** opera o celular de verdade (`mobile.*`) e nunca envia sem aprovação.
- **Falta no zylos:** canal estável de WhatsApp em `crates/zylos-channels` (hoje só via tela do celular).

#### P1 · Guardião de privacidade e LGPD (`guardiao-privacidade`)
- **O que faz:** Lista onde os dados do usuário estão expostos, prepara pedidos de exclusão às empresas e acompanha a resposta.
- **No bot.toml:** `navegador.*`, `web.buscar`, `arquivos.escrever` · aprovação `sempre` para enviar pedido ou preencher formulário.
- **Como o nosso fica melhor:** registra cada passo no livro de evidências (`crates/zylos-evidence-ledger`).
- **Falta no zylos:** lista de canais de contato de encarregados de dados das empresas.

#### P1 · Acompanhador de processos e prazos (`processos-prazos`)
- **O que faz:** Acompanha andamentos de processos pelo número e calcula prazos com feriados forenses.
- **No bot.toml:** `web.buscar`, `web.ler`, `navegador.*`, `programa.executar`, `memoria.*` · sem aprovação (só lê).
- **Como o nosso fica melhor:** cálculo de prazo em código, não estimado pelo modelo.
- **Falta no zylos:** acesso estável aos sistemas dos tribunais.

#### P1 · Finanças pessoais (`financas-pessoais`)
- **O que faz:** Importa extratos (OFX/CSV), classifica gastos, acha assinaturas esquecidas e projeta o saldo.
- **No bot.toml:** `documentos.importar`, `programa.executar`, `arquivos.escrever`, `memoria.*` · sem aprovação (não movimenta dinheiro).
- **Como o nosso fica melhor:** dados ficam na máquina; conta feita em código.
- **Falta no zylos:** leitores de extrato dos bancos brasileiros.

#### P1 · Comparador de compras e preços (`comparador-precos`)
- **O que faz:** Acompanha preços em lojas brasileiras e avisa quando atingem o valor desejado.
- **No bot.toml:** `navegador.*`, `web.buscar`, `memoria.*` · aprovação `sempre` para comprar.
- **Como o nosso fica melhor:** navegador real e teto de gasto; nunca compra sozinho.
- **Falta no zylos:** leitores por loja.

#### P1 · Gestor de documentos da casa (`documentos-casa`)
- **O que faz:** Organiza contratos, garantias, apólices e recibos e avisa vencimentos.
- **No bot.toml:** `documentos.*`, `memoria.*`, `arquivos.*` · sem aprovação.
- **Como o nosso fica melhor:** busca em documentos e leitura de imagem/scan (`crates/zylos-vlm-ocr`).
- **Falta no zylos:** nada.

#### P1 · Planejador de viagens (`planejador-viagens`)
- **O que faz:** Pesquisa transporte, hospedagem e roteiro dentro do orçamento.
- **No bot.toml:** `web.buscar`, `web.ler`, `navegador.*`, `arquivos.escrever` · aprovação `sempre` para reservar ou pagar.
- **Como o nosso fica melhor:** o fluxo "Travel Planning Agents" do Langflow é só um exemplo; o nosso navega, guarda preferências e respeita teto.
- **Falta no zylos:** nada para pesquisar; integração com reservas para fechar.

#### P1 · Preparador de consultas de saúde (`preparador-saude`)
- **O que faz:** Organiza exames, consultas e remédios e prepara perguntas para o médico, sem diagnosticar.
- **No bot.toml:** `memoria.*`, `documentos.*`, `arquivos.escrever` · aprovação `sempre` para marcar ou cancelar consulta.
- **Como o nosso fica melhor:** dados sensíveis ficam no cofre local (`crates/zylos-vault`).
- **Falta no zylos:** nada.

#### P2 · Professor de idiomas para brasileiros (`professor-idiomas`)
- **O que faz:** Ensina inglês/espanhol comparando com o português e corrige os erros típicos de brasileiros.
- **No bot.toml:** `memoria.*`, `arquivos.escrever` · sem aprovação.
- **Como o nosso fica melhor:** memória do progresso do aluno; complementa o `tutor-personalizado`.
- **Falta no zylos:** material de erros típicos por idioma.

## Descartados e por quê

- **github.com/ruvnet/ruflo:** quase tudo é infraestrutura de enxame (consenso, hive-mind, flow-nexus, sublinear) que depende de servidores MCP próprios. `.claude/agents/goal/agent.md` é pseudocódigo com conceitos especulativos (nota 2); `core/researcher.md` depende do MCP claude-flow (nota 3).
- **github.com/paperclipai/paperclip:** 40 skills, quase todas de manutenção do próprio projeto (release, PR, storybook, changelog).
- **github.com/Anil-matcha/awesome-grok-bot:** só README, sem licença e sem código.
- **github.com/CopilotKit/OpenBot, github.com/CopilotKit/OpenDuet:** exemplos de integração e skills internas; não são bots de tarefa.
- **github.com/crewAIInc/crewAI:** modelos `agents.yaml` genéricos (pesquisador/analista), rasos.
- **github.com/xai-org/grok-build:** prompts internos do agente de código; o zylos já tem o `programador`.
- **github.com/openclaw/openclaw:** 52 skills que embrulham programas de linha de comando (github, notion, obsidian, 1password, lembretes da Apple); o zylos já tem ferramentas próprias. Ficam como ideia: `skills/gh-issues` (pega issues e abre PR) e `skills/oracle` (segunda opinião de outro modelo).
- **github.com/langflow-ai/langflow:** 27 fluxos prontos; são fluxos, não bots. Podem entrar pelo importador de fluxos do zylos.
- **github.com/rerun-build/rerun:** licença AGPL-3.0 (só ideias) e skills de manutenção do próprio app.
- **github.com/mobile-dev-inc/maestro:** `.claude/agents/diagnose-maestro-failure.md` é preso ao framework Maestro; o resto é release.
- **github.com/vercel/sandbox, github.com/langchain-ai/smithtune:** uma skill cada, de uso da própria ferramenta.
- **github.com/unclecode/crawl4ai, langchain, langgraph, langsmith-cli, openmuse, OpenDots:** não têm bots prontos.
- **github.com/langchain-ai/langsmith-agent-lifecycle-workshop:** didático e preso ao LangSmith; a ideia do supervisor com aprovação humana já existe no zylos.
- **agency-agents (seleção):** `support/support-legal-compliance-checker.md` (60% enchimento), `marketing/marketing-pr-communications-manager.md` e `finance/finance-investment-researcher.md` (nota 3, sem processo verificável), `strategy/nexus-strategy.md` (é manual de orquestração, não bot). Divisões `game-development`, `spatial-computing`, `paid-media` em grande parte ficam de fora por serem nicho ou duplicarem bots já listados.
- **hermes-agent (seleção):** `optional-skills/finance/dcf-model` e `comps-analysis` têm licença Apache-2.0 de autoria da Anthropic, prosa repetitiva e dependem de arquivos ausentes (`excel-author`, `recalc.py`) e de serviços pagos (nota 2): servem só como lista de checagens para o nosso modelo de avaliação de empresa.
- **ecc (seleção):** `customer-billing-ops` mexe em cobrança real (Stripe) e devolve dinheiro: alto risco como bot autônomo; `investor-materials` e `article-writing` (nota 3) ficam absorvidos por bots mais completos.


## Resumo em números

Total: **73 bots** (P0: 36 · P1: 36 · P2: 1), contados pelos cabeçalhos deste documento.

| Área | Bots |
|---|---|
| Engenharia de Software | 9 |
| Testes e Qualidade | 6 |
| Segurança | 4 |
| Dados e análise | 3 |
| Design e criação visual | 4 |
| Pesquisa e investigação | 4 |
| Escrita e conteúdo | 4 |
| Marketing e mídia paga | 3 |
| Vendas e prospecção | 2 |
| Finanças, investimentos e captação | 3 |
| Jurídico e conformidade | 2 |
| Suporte e sucesso do cliente | 2 |
| Produto e gestão de projetos | 2 |
| Operações e cadeia de suprimentos | 2 |
| Empresa e coordenação | 3 |
| Celular e computador | 3 |
| Nichos | 4 |
| Lacunas | 13 |

## Correções do juiz independente

Um segundo modelo (GPT-6 Astra via GhostCLI), com acesso aos clones e ao código do zylos, tentou refutar 18 bots. Correções aplicadas: `programa.py` não é ferramenta (é nome de arquivo), troquei por `programa.executar` em todos os `bot.toml`; a licença das skills de finanças do hermes ficou explícita; `recalc.py` existe na skill irmã `excel-author`, texto corrigido. Ficam em aberto para a próxima rodada: a fonte do Raven citada no `automatizador-navegador` (`filesystem.py`) é de arquivos, não de navegador; `verificador-adversarial-dual` pode virar um modo do `revisor-codigo`; `pesquisador-acoes-eua` só rende bem com um leitor de dados estruturados da SEC (XBRL). Oito contagens de linhas diferem em 1 do real (dentro da margem de 3 declarada).
