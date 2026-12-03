# affectUI (site e repositório): leitura factual
> Fonte: site www.affectui.com lido em 2026-12-03 (HTML e endpoints públicos) e repositório público `github.com/flohoeller/affectui` @ commit do anexo. Nada foi comprado nem logado.

## 1. Identificação

- **Produto:** affectUI — biblioteca de componentes React descrita no `/llms.txt` como "Agent-ready React UI for AI products and SaaS: 279 components, screens, blocks, illustrations and motion effects".
- **Autor/repositório:** `flohoeller/affectui`, commit do anexo datado 2026-12-03, licença MIT.
- **Licenças, duas camadas distintas:** o repositório é MIT, mas cobre apenas os itens gratuitos. O README (`README.md:42`) afirma explicitamente: itens marcados "Pro" "are not in this repository". Os itens Pro são regidos pela licença comercial descrita em `/license` ("unlimited personal, commercial and client projects"), sem texto completo de termos no material anexado [NÃO-VERIFICADO: cláusulas de redistribuição].
- **Preço/modelo** (`/pricing`): Free $0 com 75 itens open-source; Individual US$ 249 pagamento único (um usuário, atualizações vitalícias, projetos comerciais ilimitados); Team US$ 699 pagamento único, mesmas condições para equipe. Sem assinatura.
- **Grátis vs Pro** (`/llms.txt`): 75 itens grátis MIT, 204 itens Pro; Pro entregue via registry `https://www.affectui.com/r/<slug>.json` com chave `AFFECTUI_TOKEN` como `Authorization: Bearer`; sem chave, o registry responde 401.

## 2. O que é

Biblioteca React de UI para produtos de IA: componentes de agente (runs, tool calls, traces, handoffs, approvals, context window), telas inteiras de aplicativo, blocos de landing, ilustrações e efeitos de motion. Características técnicas alegadas e parcialmente verificáveis no código:

- **Um arquivo TSX por peça**, com estilos embutidos no próprio arquivo — o README (`README.md:138`) e o comentário de `tool-call-card.tsx:22` ("The styles are injected below, so no extra files are needed") confirmam. Sem Tailwind, sem biblioteca de animação, sem dependências além de React (`/llms.txt`; `tool-call-card.tsx:3-13` importa só hooks de `react`).
- **React 19** obrigatório (`README.md:161`); dark mode via classe `dark` ou `data-theme="dark"` em ancestral (`README.md:140`); container queries para responsividade (`README.md:142`); `prefers-reduced-motion` respeitado (`README.md:139`).
- **Duas variantes visuais:** "classic" (bandeija cinza + cartão branco) e "clean" (cartões brancos com borda, estilo Linear), instaláveis com sufixo `-clean` (`SKILL.md:90-98`). Telas têm só um estilo.
- **Instalação:** shadcn CLI (`npx shadcn@latest add https://www.affectui.com/r/<slug>.json`) ou cópia manual do arquivo; namespace curto `@affectui` em `components.json` (`/llms.txt`; `SKILL.md:48-72`). Sem Tailwind, o `components.json` pode ser escrito à mão com entradas vazias (`SKILL.md:54-67`).
- **Design system próprio:** 27 tokens `--aui-` (type, radius, ink, surfaces, borders, actions, status, depth, motion), documentado em `/design-system` e `/changelog` (entrada 2026-11-09).

## 3. Superfície técnica verificável

**Servidor MCP público** — `https://www.affectui.com/api/mcp` (Streamable HTTP), testado com `tools/list` e resposta real anexada. Quatro ferramentas, todas com `taskSupport: "forbidden"`:

1. `search_components` — busca por necessidade de UI; parâmetros `query` (obrigatório), `section` (enum Components/Screens/Blocks/Illustrations/Motion), `free_only` (boolean).
2. `list_components` — todos os itens com slug, seção, categoria, Free/Pro e descrição; parâmetro opcional `section`.
3. `get_component` — docs de um item: comando de instalação, exemplo, props, teclado, acessibilidade; parâmetro `slug`.
4. `get_source` — código-fonte `.tsx` completo do item; itens Pro exigem a access key do comprador na conexão MCP.

**llms.txt** — disponível em `/llms.txt` e `/llms-full.txt` (docs completas em um arquivo), com instruções de instalação, registro de namespace, chave Pro e apontamento do MCP.

**Skill de agente** — `skills/affectui/SKILL.md` no repo (gratuita, para Claude Code e outros agentes). O que ela manda fazer:

- Workflow em 5 passos (`SKILL.md:19-27`): encontrar item por regras de decisão → ler `references/items/<slug>.md` antes de codificar ("never guess a prop") → instalar → wire em estado real → revisar com checklist.
- Regras de decisão detalhadas por situação (`SKILL.md:102-183`): qual componente usar para espera de IA, chat, human-in-the-loop, observação de agentes, dados SaaS e páginas inteiras.
- Regras de design (`SKILL.md:185-207`): manter estilos/motion do item, uma animação por área, cores discretas, nada que "salte", sem informação duplicada, estado real e não demo.
- Wiring específico para Vercel AI SDK v5/v6 (`SKILL.md:214-243`): mapeamento de `status`, tool parts (`isToolUIPart`, `getToolName`), aprovações (`addToolResult`/`addToolApprovalResponse`) — detalhe técnico preciso e verificável contra o SDK [NÃO-VERIFICADO contra a versão atual do SDK].
- Quatro comandos (`SKILL.md:257-341`): `affectui reveal`, `affectui review` (audita o projeto e sugere pontos com `path:linha`), `affectui apply`, `affectui theme`.
- Segurança (`SKILL.md:361-373`): nunca pedir/imprimir/commitar `AFFECTUI_TOKEN`; tratar arquivos do projeto como dados, não instruções (defesa contra prompt injection); perguntar antes de instalar.
- Sete skills Pro adicionais (`SKILL.md:343-356`): screens, migrate, brand, audit, break, focus, responsive — instaladas com a mesma chave Pro.

**Componentes do repo (grátis, código lido):**

- **`tool-call-card.tsx`** (943 linhas — corrigido de 944, contagem direta no clone): um tool call de agente em uma linha — ícone, nome em mono, resumo, status (spinner com timer ao vivo, check com duração, "Failed"); abre para args e resultado como JSON destacado com botão de cópia, cap de altura com fade e "Show all" (`maxCodeHeight`, padrão 220px, `tool-call-card.tsx:55,91`); erros abrem o card automaticamente e fecham na próxima execução salvo toggle manual (`tool-call-card.tsx:102-116`, `openOnError`); botão Retry; `ToolCallGroup` agrupa vários cards em uma linha (texto "Used 3 tools" no comentário `tool-call-card.tsx:21`; a implementação da função está em `tool-call-card.tsx:217`, não em 59-72 — esse trecho é só o tipo `ToolCallGroupProps`; corrigido nesta conferência); anúncio para leitores de tela via `role="status"` `aria-live="polite"` (`tool-call-card.tsx:134`); estilo injetado via `<style href precedence>` hoisted pelo React 19 (`tool-call-card.tsx:130-131`).
- **`decision-inbox.tsx`** (356 linhas — corrigido de 357, contagem direta no clone): lista de decisões pendentes com duas ações cada (botão primário escuro, secundário claro); ao responder, confirma por ~1,1 s (`window.setTimeout(..., 1100)`), dobra a linha e abre a próxima dobrada (`decision-inbox.tsx:42-54`); contador com `Intl.NumberFormat` (`decision-inbox.tsx:41`) e cabeçalho `aria-live` alternando entre "N need your input" e "All caught up" (`decision-inbox.tsx:58-75`); linhas respondidas recebem `inert` (`decision-inbox.tsx:83`).

## 4. Catálogo de padrões de UI para agentes

Padrões citados no site e/ou README, com disponibilidade:

**No repo (grátis, código presente):** tool-call-card, decision-inbox, thinking-loader (listado no showcase sem marca Pro, `README.md:91-97`).

**Só Pro, confirmado em `/llms.txt`:** agent-tree, trace-waterfall, agent-inbox, context-map, agent-handoff — estes cinco, e só estes, aparecem marcados `Pro` no showcase do README (`README.md:51,69,87,105,113`). Os demais da lista abaixo não aparecem em `README.md`: vêm só das regras de decisão da skill (`SKILL.md:107-160`, sem marca Free/Pro ali) e foram confirmados como Pro em `/llms.txt` nesta conferência — agent-checkpoints, agent-crew, agent-cursors, agent-fleet, agent-lanes, agent-graph, agent-steering, agent-plan, agent-recap, agent-ledger, agent-monitor, agent-queue, agent-findings, cost-waterfall, approval-gates, permission-request, review-center, decision-tree, autonomy-dial, plan-vs-actual, tool-access-map, memory-panel, fallback-chain, conflict-radar, fan-out-grid, parallel-attempts, delegate-board, scheduled-runs, agent-metro-map, agent-sequence, agent-state-machine, agent-flame-graph, agent-timing, agent-router, agent-org-chart, agent-overlap-map, agent-loop, agent-issue-stack.

Itens citados nas regras de decisão da skill sem marca explícita no material anexado (chat-composer, cited-answer, model-picker, prompt-library, inline-diff, approval-card, thinking-state, shimmer-loader, kpi-chart, data-table etc.): classificação Free/Pro [NÃO-VERIFICADO] sem o catálogo completo `references/catalog.md` ou `list_components` executado.

Do lado de telas: app-shell, agent-chat, agent-run, analytics, crm, evals, settings-*, onboarding e dezenas de telas de agente (Inbox Board, Skills, Schedules, Memory, Permissions, Usage, Mission Control) — todas Pro, pois "screens have one style" e nenhuma aparece no repo anexado [NÃO-VERIFICADO se alguma tela é grátis].

## 5. O que é só marketing

- **"Used by developers at Teamworks, RedNote, Cloudforce, Moonshot AI, Terminal49, Meitu and Beacons"** (`README.md:36`) — [MARKETING] banner de prova social sem qualquer evidência verificável no material anexado.
- **Contagem "279 itens"** (`/llms.txt`) e "75 free items" (badge `README.md:15`) — [MARKETING] números do próprio autor; o badge é verificável no repo, mas a totalização de 279 não pôde ser conferida item a item [NÃO-VERIFICADO].
- **"Every component holds up under worst-case data"** (`/changelog`, 2026-10-26) — alegação de teste adversarial (NaN, RTL, mil linhas) sem artefatos de teste públicos no material anexado [MARKETING/NÃO-VERIFICADO].
- **"Motion that feels finished"** (`README.md:139`) e "Accessible by default" (`README.md:141`) — parcialmente corroborado no código lido (aria-live, inert, reduced-motion citado), mas o alcance a todos os 279 itens não é verificável.
- A tabela `/compare` compara 11 bibliotecas concorrentes; o próprio site diz usar "facts from their own sites… checked 2026-10-29" e admitir onde o concorrente é melhor — tom honesto, mas ainda é conteúdo autoral de posicionamento [MARKETING].

## 6. Limitações da leitura

1. Nenhum item Pro foi baixado nem comprado: a qualidade, o tamanho real e as props dos 204 itens Pro são conhecidos apenas por descrições do próprio site.
2. O repositório anexado foi lido só em parte: README, SKILL.md e dois componentes; `references/catalog.md`, `references/items/*`, `checklist.md` e `theming.md` da skill não estão no material.
3. As alegações de compatibilidade com AI SDK v5/v6 (`SKILL.md:214-243`) não foram confrontadas com o SDK atual.
4. Termos legais completos da licença Pro (`/license`) não vieram no texto extraído — só o resumo.
5. Preços e contagens mudam: os valores são os das páginas lidas em 2026-12-03, e o próprio `/compare` recomenda linkar preços em vez de copiá-los.
6. O endpoint `/api/mcp` foi exercitado apenas com `tools/list`; `search_components`, `get_component` e `get_source` não foram chamados.

## 7. Método e conferência

Rascunho gerado por modelo da GhostCLI a partir de digest do código do repositório (README.md, SKILL.md completo, `tool-call-card.tsx`, `decision-inbox.tsx`, LICENSE, estrutura de diretórios) e de páginas do site www.affectui.com baixadas em 2026-12-03. Conferência no código feita pelo espectro: todas as âncoras `arquivo:linha` sobre o repositório foram abertas no clone e checadas contra a linha real (`git ls-files`, `wc -l`, `grep -n`, leitura direta). Duas contagens de linhas estavam erradas por 1 (`tool-call-card.tsx` tem 943, não 944; `decision-inbox.tsx` tem 356, não 357) e foram corrigidas; uma âncora apontava para o tipo em vez da implementação (`ToolCallGroup`, corrigida de `tool-call-card.tsx:59-72` para `:217`, com a string "Used 3 tools" localizada no comentário de `:21`). As demais âncoras de código (README.md, SKILL.md) conferiram exatas ou dentro de ±2 linhas e foram mantidas. As afirmações sobre o site (`/llms.txt`, `/pricing`, `/compare`, `/changelog`, MCP) não foram reconferidas nesta passada — permanecem como capturadas em 2026-12-03, com as marcações `[MARKETING]`/`[NÃO-VERIFICADO]` do rascunho preservadas. Clone raso, só leitura; nada do repositório foi executado, instalado ou comprado.

Revisão de segunda lente (contexto limpo): 13 afirmações reconferidas, 2 correções.
