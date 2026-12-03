> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# triggerdotdev/trigger.dev — relatório espectro

## Veredito (uma frase)
Repositório maduro de plataforma de jobs em TypeScript cujo valor verificável para o zylos, nesta rodada, está no pipeline de "docs vivos" com portão de links e fila de commits em espera, e não em código reaproveitável (Apache-2.0, TypeScript acoplado a SaaS).

## O que o repositório faz de verdade (lido no código)
1. Pipeline de "docs vivos": reconstrói a branch `docs-live` como o commit de release (tag `docs-release-*` mais nova válida) mais todos os commits só-de-docs de `main` posteriores, aplicados por cherry-pick em ordem — `.github/scripts/publish-docs.sh`, símbolo `build`.
2. Commits de docs que conflitam ou quebram links ficam "waiting": o replay segura o commit, tenta os seguintes e registra o motivo (`conflict: <arquivos>` ou `broken-link`) no trailer `Docs-Waiting` — `.github/scripts/publish-docs.sh`, símbolos `replay` e `publish`.
3. Auto-reparo por poda: depois de estabilizar os links, o script tenta soltar cada commit held um a um; se os links passam sem ele, ele sai da fila e é reaplicado no fim — `.github/scripts/publish-docs.sh`, símbolo `hold_until_links_pass` (laço final com `changed`).
4. Idempotência de publicação: compara a árvore resultante, o release e a lista de waiting com o estado atual de `docs-live`; se nada mudou, reporta "nothing to publish" e não cria commit — `.github/scripts/publish-docs.sh`, símbolo `publish`.
5. Estado de publicação embutido em trailers do commit (`Docs-Release`, `Docs-Included`, `Docs-Waiting`, `Docs-Baseline`), em vez de banco externo; `trailer_values` lê esse estado para reconstruir a rodada seguinte — `.github/scripts/publish-docs.sh`, símbolo `trailer_values`.
6. Validação de tag de release antes de publicar: uma tag só vale se não deixar os docs vivos mais antigos e se estiver em `main` ou ramificada da ponta de `docs-live` — `.github/scripts/publish-docs.sh`, símbolos `tag_problem` e `check_tag`.
7. Portão de links configurável: o verificador é `npx mintlify broken-links`, injetável por `LINK_CHECK_CMD`, e roda dentro do worktree descartável — `.github/scripts/publish-docs.sh`, símbolo `links_ok`.
8. Captura de região do dashboard em JSX estático para figuras de documentação: converte tags interativas em div/span, remove classes de interação (hover/focus/active/transitions), mantém classes de estilo, e SVG pode virar `<Icon name="TODO">` — `.claude/skills/docs-dashboard-figures/capture.js`, símbolo `window.__figureCapture`.
9. Página de docs com botões de copiar Markdown e copiar prompt, feedback, indicador de atualização (`PageFreshness`) e redirect por heurística de slug quebrado (`fallbackRedirect`) — `apps/docs/app/(docs)/[...slug]/page.tsx`, símbolos `getPage` e `PageFreshness`.
10. Governança de código com IA institucionalizada: regras versionadas (`.claude/rules/database-safety.md`, `.claude/rules/docs-writing.md`), agentes revisores (`.claude/agents/code-reviewer.md`) e workflow dedicado a auditar o próprio arquivo de instruções — âncora de árvore: `.github/workflows/claude-md-audit.yml`.

Nota de escopo: os fatos do rascunho sobre `packages/slack`, `packages/linear`, `packages/python` e `packages/schema-to-json` não puderam ser conferidos no código desta rodada e foram removidos.

## Mecanismos que valem para o zylos
1. **Pipeline de publicação com portão de verificação e fila de "waiting"** (`build`/`publish`): só entra no artefato publicado o que passa no verificador; o que falha fica numa fila com motivo legível, e a poda automática tenta reintroduzir o que voltou a passar. Importa para o zylos como modelo de portão diferencial para artefatos gerados (docs do cockpit, skills, playbooks) — mesma ideia dos itens 34.4 e 35.4 do plano, mas com a peça que falta: a fila com motivo e o auto-reparo.
2. **Estado de publicação em trailers do commit** (`trailer_values`/`publish`): o estado vive junto do artefato, sem banco externo; qualquer rodada futura reconstrói o contexto lendo os trailers. Para o zylos, é um desenho simples de metadados assináveis junto do snapshot (35.4).
3. **Idempotência por comparação de árvore** (`publish`): publicar duas vezes o mesmo conteúdo não cria versão nova — evita ruído de histórico no assimilador/portão do zylos (34.4).
4. **Captura de UI congelada para docs** (`window.__figureCapture`): menos relevante, mas a ideia de "congelar interação" ao documentar uma UI serve para a documentação do cockpit Leptos.

## O que já existe no plano do zylos
- Portão diferencial / só entra o que passa na verificação → **34.4** (portão diferencial do assimilador) e **35.4** (assinatura Ed25519 com anti-replay de plugins, skills e piso de segurança).
- Gatilhos e eventos externos → **34.12** (gatilhos por evento, inclui webhook) e **37.19** (eventos externos entrando na execução + aprovação pelo chat).
- Aprovação fora do cockpit e regras/expiração → **15.8**, **15.5/15.6**, **37.19**.
- Preempção no canal → **35.10**.
- Rastro com spans e ligação evidência↔ferramenta → **14.5/14.6**.
- Declarações geradas de esquemas → **30.5**.
- Skills verificadas por execução → **34.8**.
Os mecanismos de webhook HMAC, espelho de plano, HITL por botão, guardas anti-laço, OTEL em subprocessos e conversão de esquemas citados no rascunho foram removidos por falta de verificação no código — os itens de plano acima permanecem como cobertura, sem depender deste repositório.

## O que construir no zylos (como e por quê)
O mecanismo sem casa no plano é a **fila de artefatos reprovados com motivo e auto-reparo por poda**, aplicada ao portão de publicação de artefatos do zylos (docs, skills geradas, playbooks). O 34.4 define o portão; nada define o que acontece com o que o portão reprova. Em Rust: módulo `zylos-publica` (no `zylos-cli` ou no daemon). Passos: (1) definir um verificador por tipo de artefato (links, teste de execução para skills); (2) publicar como snapshot assinado (35.4) com metadados equivalentes aos trailers (release base, incluídos, aguardando); (3) idempotência por hash da árvore do snapshot; (4) fila de itens aguardando com motivo, visível no cockpit, com tentativa de reintrodução limitada a um item por rodada para não explodir combinatória. Riscos: a poda de subconjunto pode custar caro — limitar como o original faz; e o usuário precisa distinguir "publicado" de "aguardando" na superfície do cockpit.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.72 | P2 | 3 d | Docs e skills do zylos nunca entram quebrados: o que falha verificação fica "aguardando" com motivo visível no cockpit | Publicar doc com link quebrado → item marcado "aguardando" com motivo; corrigido o link, o item é reintroduzido sem intervenção manual |
| F39.73 | P2 | 2 d | Snapshot publicado é idempotente e assinado; republicar o mesmo conteúdo não cria versão nova | Rodar a publicação duas vezes sem mudança → a segunda reporta "nada a publicar" (hash da árvore igual) |

## Licença e riscos de reaproveitamento
Apache-2.0: permissiva; exige preservar avisos e atribuição se algo for copiado literalmente. O risco real é o acoplamento: quase tudo é TypeScript amarrado a SaaS (Mintlify, Next.js, infra própria) — o valor é o desenho (portão de links, fila de waiting, estado em trailers, idempotência por árvore), não o código. Nada portável direto para Rust sem reescrita.

## Recomendação (uma linha)
Adotar o pipeline de docs vivos como referência de desenho para o portão de publicação de artefatos do zylos (34.4/35.4 + F39.72/F39.73), sem copiar código.

## Conferência automática das âncoras

7 caminhos citados; todos encontrados na árvore do repositório. 15 símbolos citados; todos achados nos arquivos lidos. Houve um passe de correção das âncoras.
