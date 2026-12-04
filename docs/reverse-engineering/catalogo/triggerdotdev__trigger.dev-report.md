> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# triggerdotdev/trigger.dev — relatório espectro

## Veredito (uma frase)
Repositório maduro de plataforma de jobs em TypeScript cujo valor verificável para o zylos, nesta rodada, está no pipeline de "docs vivos" com portão de links, fila de commits em espera e estado em trailers de commit — e não em código reaproveitável (Apache-2.0, TypeScript acoplado a SaaS).

## O que o repositório faz de verdade (lido no código)
1. Pipeline de "docs vivos": reconstrói a branch `docs-live` como o commit de release (tag `docs-release-*` mais nova válida) mais todos os commits só-de-docs de `main` posteriores, aplicados por cherry-pick em ordem — `.github/scripts/publish-docs.sh`, símbolo `build`.
2. Commits de docs que conflitam ou quebram links ficam "waiting": o replay segura o commit, tenta os seguintes e registra o motivo (`conflict: <arquivos>` ou `broken-link`) no trailer `Docs-Waiting` — `.github/scripts/publish-docs.sh`, símbolos `replay` e `publish`.
3. Auto-reparo por poda: depois de estabilizar os links, o script tenta soltar cada commit held um a um; se os links passam sem ele, ele sai da fila e a rodada continua — `.github/scripts/publish-docs.sh`, símbolo `hold_until_links_pass` (laço final com `changed`).
4. Idempotência de publicação: compara a árvore resultante, o release e a lista de waiting com o estado atual de `docs-live`; se nada mudou, reporta "nothing to publish" e não cria commit — `.github/scripts/publish-docs.sh`, símbolo `publish`.
5. Estado de publicação embutido em trailers do commit (`Docs-Release`, `Docs-Included`, `Docs-Waiting`, `Docs-Baseline`), em vez de banco externo; `trailer_values` lê esse estado para reconstruir a rodada seguinte — `.github/scripts/publish-docs.sh`, símbolo `trailer_values`.
6. Validação de tag de release antes de publicar: uma tag só vale se não deixar os docs vivos mais antigos e se estiver em `main` ou ramificada da ponta de `docs-live` — `.github/scripts/publish-docs.sh`, símbolos `tag_problem` e `check_tag`.
7. Portão de links configurável: o verificador é `npx mintlify broken-links`, injetável por `LINK_CHECK_CMD`, e roda dentro do worktree descartável — `.github/scripts/publish-docs.sh`, símbolo `links_ok`.
8. Captura de região do dashboard em JSX estático para figuras de documentação: converte tags interativas em div/span, remove classes de interação (hover/focus/active/transitions), mantém classes de estilo, e SVG pode virar `<Icon name="TODO">` — `.claude/skills/docs-dashboard-figures/capture.js`, símbolo `window.__figureCapture`.
9. Página de docs não encontrada que vira busca: extrai palavras do caminho (`pathWords`), registra o evento `docs_not_found` com o referrer (onde estava o link quebrado) e mostra resultados de busca imediatos — `apps/docs/components/not-found-search.tsx`, símbolos `pathWords` e `NotFoundSearch`.
10. Respostas do "Ask AI" com rastro de ferramentas e citações renumeradas: só o texto depois da última chamada de ferramenta é a resposta (`answerOf`), citações `[n]` viram 1, 2, 3 em ordem de leitura, imagens escritas pelo modelo nunca carregam (`AnswerImage` vira link) — `apps/docs/components/ask-answer.tsx`, símbolos `answerOf`, `Trail` e `AnswerImage`.
11. Camada de compatibilidade que reimplementa componentes do Mintlify (Note, Tabs, Steps, Card, CodeGroup) com os tokens do próprio dashboard, para renderizar MDX legado sem mudança — `apps/docs/components/mintlify.tsx`, símbolos `CalloutBox` e `Steps`.
12. Governança de código com IA institucionalizada: regras versionadas (`.claude/rules/database-safety.md`, `.claude/rules/docs-writing.md`), agentes revisores (`.claude/agents/code-reviewer.md`) e workflow dedicado a auditar o próprio arquivo de instruções — âncora de árvore: `.github/workflows/claude-md-audit.yml`.

Nota de escopo: fatos sobre `packages/slack`, `packages/linear`, `packages/python`, `packages/schema-to-json` e sobre a página de docs com `getPage`/`PageFreshness` não puderam ser conferidos no código desta rodada e foram removidos.

## Mecanismos que valem para o zylos
1. **Pipeline de publicação com portão de verificação e fila de "waiting"** (`build`/`publish`): só entra no artefato publicado o que passa no verificador; o que falha fica numa fila com motivo legível, e a poda automática tenta reintroduzir o que voltou a passar. Importa para o zylos como modelo de portão diferencial para artefatos gerados (docs do cockpit, skills, playbooks) — mesma ideia dos itens 34.4 e 35.4 do plano, mas com a peça que falta: a fila com motivo e o auto-reparo.
2. **Estado de publicação em trailers do commit** (`trailer_values`/`publish`): o estado vive junto do artefato, sem banco externo; qualquer rodada futura reconstrói o contexto lendo os trailers. Para o zylos, é um desenho simples de metadados assináveis junto do snapshot (35.4).
3. **Idempotência por comparação de árvore** (`publish`): publicar duas vezes o mesmo conteúdo não cria versão nova — evita ruído de histórico no assimilador/portão do zylos (34.4).
4. **404 que diagnostica e sugere** (`NotFoundSearch`): registrar onde estava o link quebrado e oferecer o mais próximo muda a experiência de "erro" para "recuperação". Serve para a documentação e para mensagens de erro do cockpit do zylos.
5. **Captura de UI congelada para docs** (`window.__figureCapture`): menos relevante, mas a ideia de "congelar interação" ao documentar uma UI serve para a documentação do cockpit Leptos.

## O que já existe no plano do zylos
- Portão diferencial / só entra o que passa na verificação → **34.4** (portão diferencial do assimilador) e **35.4** (assinatura Ed25519 com anti-replay de plugins, skills e piso de segurança).
- Gatilhos e eventos externos → **34.12** (gatilhos por evento, inclui webhook) e **37.19** (eventos externos entrando na execução + aprovação pelo chat).
- Aprovação fora do cockpit e regras/expiração → **15.8**, **15.5/15.6**, **37.19**.
- Preempção no canal → **35.10**.
- Rastro com spans e ligação evidência↔ferramenta → **14.5/14.6**.
- Declarações geradas de esquemas → **30.5**.
- Skills verificadas por execução → **34.8**.
- Documentação com capturas e guias → **26.8** (guia com capturas) e **34.2** (rastro vira teste de regressão).
Os mecanismos de webhook HMAC, espelho de plano, HITL por botão, guardas anti-laço, OTEL em subprocessos e conversão de esquemas citados no rascunho anterior foram removidos por falta de verificação no código — os itens de plano acima permanecem como cobertura, sem depender deste repositório.

## O que construir no zylos (como e por quê)
O mecanismo sem casa no plano é a **fila de artefatos reprovados com motivo e auto-reparo por poda**, aplicada ao portão de publicação de artefatos do zylos (docs, skills geradas, playbooks). O 34.4 define o portão; nada define o que acontece com o que o portão reprova. Em Rust: módulo `zylos-publica` (no `zylos-cli` ou no daemon). Passos: (1) definir um verificador por tipo de artefato (links, teste de execução para skills); (2) publicar como snapshot assinado (35.4) com metadados equivalentes aos trailers (release base, incluídos, aguardando); (3) idempotência por hash da árvore do snapshot; (4) fila de itens aguardando com motivo, visível no cockpit, com tentativa de reintrodução limitada a um item por rodada para não explodir combinatória. Riscos: a poda de subconjunto pode custar caro — limitar como o original faz; e o usuário precisa distinguir "publicado" de "aguardando" na superfície do cockpit.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.104 | P2 | 3 d | Docs e skills do zylos nunca entram quebrados: o que falha verificação fica "aguardando" com motivo visível no cockpit | Publicar doc com link quebrado → item marcado "aguardando" com motivo; corrigido o link, o item é reintroduzido sem intervenção manual |
| F39.105 | P2 | 2 d | Snapshot publicado é idempotente e assinado; republicar o mesmo conteúdo não cria versão nova | Rodar a publicação duas vezes sem mudança → a segunda reporta "nada a publicar" (hash da árvore igual) |

## Licença e riscos de reaproveitamento
Apache-2.0: permissiva; exige preservar avisos e atribuição se algo for copiado literalmente. O risco real é o acoplamento: quase tudo é TypeScript amarrado a SaaS (Mintlify, Next.js, infra própria) — o valor é o desenho (portão de links, fila de waiting, estado em trailers, idempotência por árvore), não o código. Nada portável direto para Rust sem reescrita.

## Recomendação (uma linha)
Adotar o pipeline de docs vivos como referência de desenho para o portão de publicação de artefatos do zylos (34.4/35.4 + F39.104/F39.105), sem copiar código.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS

- Todas as âncoras verificadas existem no código: `.github/scripts/publish-docs.sh` com `build`, `replay`, `publish`, `trailer_values`, `tag_problem`, `check_tag`, `links_ok`, `hold_until_links_pass`; `capture.js` com `window.__figureCapture`; `not-found-search.tsx` com `pathWords`/`NotFoundSearch`; `ask-answer.tsx` com `answerOf`/`Trail`/`AnswerImage`; `mintlify.tsx` com `CalloutBox`/`Steps`.
- Arquivos de governança citados existem na árvore: `.claude/rules/database-safety.md`, `.claude/rules/docs-writing.md`, `.claude/agents/code-reviewer.md`, `.github/workflows/claude-md-audit.yml`.
- Afirmações centrais conferem: portão de links via `LINK_CHECK_CMD` (mintlify broken-links) em worktree descartável; idempotência por comparação de árvore + release + waiting em `publish`; motivos `conflict: <arquivos>` e `broken-link` em `Docs-Waiting`; auto-reparo por poda no laço final com `changed`; validação de tag em `tag_problem`.
- Ressalva 1: o relatório atribui ao `replay` a função de "segurar o commit e tentar os seguintes"; na verdade `replay` apenas reconstrói a árvore pulando os HELD — quem segura e reintroduz é `hold_until_links_pass`/`build`. Descrição imprecisa, mecanismo correto.
- Ressalva 2: a poda do original não é limitada a "um item por rodada" — o laço `changed` pode soltar vários commits held numa mesma execução; o limite de um por rodada é proposta do relatório para o zylos, não comportamento observado. O texto mistura as duas coisas na seção "O que construir".
- Ressalva 3: esforços (3 d / 2 d) e prioridades P2 de F39.104/F39.105 são estimativas não verificáveis pelo código; aceitáveis como julgamento, mas sem base externa.
- Itens de plano citados (34.4, 35.4, 34.12, 37.19, 15.8, 15.5/15.6, 35.10, 14.5/14.6, 30.5, 34.8, 26.8, 34.2) todos existem no índice; F39.104/F39.105 respeitam a regra de numeração ("itens novos começam em F39") e não duplicam 34.4/35.4, pois cobrem a fila/reintrodução que o plano não define.
- Remoções declaradas (slack, linear, python, getPage/PageFreshness, HMAC, HITL etc.) são coerentes com o código fornecido, que não as mostra.
- Licença Apache-2.0 declarada coincide com a detectada; a leitura de acoplamento a SaaS é opinião, mas consistente com os arquivos.

## Conferência automática das âncoras

9 caminhos citados; todos encontrados na árvore do repositório. 22 símbolos citados; não achados nos arquivos lidos: `getPage`, `PageFreshness`.
