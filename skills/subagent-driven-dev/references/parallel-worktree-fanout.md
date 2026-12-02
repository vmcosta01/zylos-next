# Fan-out paralelo de subagentes com git worktrees (escrita em código)

Use quando várias frentes de implementação independentes (fases/tasks de um plano) precisam rodar ao mesmo tempo num repo. Exceção controlada ao single-writer: cada subagente é o único escritor da SUA branch; o coordenador é o único que faz merge e edita o arquivo de status (TRACKRECORD).

## Setup
1. Commit/push do estado base numa branch integradora (ex.: `feat/<fase>-autonomo`) antes de criar worktrees — worktrees partem do HEAD dela.
2. Uma worktree + branch por frente: `git worktree add -b feat/<x> <dir-fora-do-repo>/<x> <branch-base>`.
3. `CARGO_TARGET_DIR` separado por frente em disco com espaço (ex.: `E:/zylos-target/<x>`) — target compartilhado gera file-lock e disco cheio.

## Contexto passado a cada subagente (obrigatório)
- Diretório ÚNICO de trabalho; proibido editar repo principal, outras worktrees e o arquivo de status.
- Seção exata do plano (linhas) + apêndice de docs obrigatórios; idioma dos docs.
- Arquivos compartilhados (router, mod.rs, app.rs, Cargo.toml raiz): só edições mínimas e aditivas — merge depois.
- Comando de push que funciona no ambiente; comandos de verificação (test/clippy/check wasm).
- "Sessão pode cair se ficar longa: seja eficiente, saídas curtas (tail/grep), commit+push após cada sub-task." — sem isso o trabalho fica não commitado quando o agente morre.
- Matar processos em background antes de terminar.
- RETURN: status por task + commits + saídas reais de teste.

## Recuperação quando um subagente cai (erro de transporte/API)
Subagentes longos (>1h, ~80-110 mensagens) caem com HTTP 400 do provedor; é recorrente, planeje para isso.
1. `git log --oneline <base>..HEAD; git status --short` na worktree + `tail -c 2500` do transcript live para ver o último passo.
2. Salvar WIP imediatamente: `git add -A && git commit -m "wip(<x>): ... salvo após queda"` (não perder trabalho; marque como NÃO verificado).
3. Re-despachar um subagente "CONTINUE" com: commits feitos (hash + o que cobrem), commit WIP a validar primeiro, o próximo passo que o anterior ia fazer, e a nota de matar processos órfãos `cargo/trunk/rustc` se o build travar em "Blocking waiting for file lock".
4. Avisar o usuário em 1 parágrafo curto: o que já está commitado, o que é rascunho, o que foi re-despachado.

- Se cair de novo (2ª queda), o re-despacho deve ser um roteiro de PASSOS numerados e curtos (verificar WIP → build → medir → relatório), não uma descrição aberta; menos mensagens = menos chance de cair.
- Builds longos (release WASM levou ~25 min com outras frentes competindo CPU): instruir rodar em foreground com timeout grande e log em arquivo (`> E:/.../x.log 2>&1`), não polling repetido de processo em background — o subagente morre por "waiting for model response"/timeout enquanto espera.
- Subagente "interrupted" sem resumo: o trabalho pode estar commitado E não pushado — sempre `git log`/`status` em TODAS as worktrees, commitar WIP e pushar tudo antes de re-despachar.
- Para frentes que caíram após commitar tudo, o coordenador pode verificar ele mesmo (test + clippy + check wasm num único comando em background) em vez de re-despachar.

## Integração
- Ao terminar cada frente: conferir `git status` limpo e `git ls-remote origin <branch>` == HEAD (não confiar no auto-relato).
- Merge sequencial na integradora, parando no primeiro conflito: `for b in ...; do git merge --no-edit -q feat/<b> || { git diff --name-only --diff-filter=U; break; }; done`. Ordem: docs-only primeiro, depois frentes com menos edits em arquivos compartilhados.
- Conflitos em arquivos compartilhados (router `.merge(x)`, `let x = ...`, enum Tab, match arms, `mod x;`, chaves i18n, listas de `use`) são quase sempre UNIÃO dos dois lados: resolva com regex `<<<<<<< HEAD\n(.*?)=======\n(.*?)>>>>>>> branch` → `a+b`, com ajustes: na cadeia do router a última linha de `.merge(...)` leva a vírgula; em lista de imports, inserir o novo nome na lista HEAD; em match arms de `view!`, conferir que o arm anterior fechou (`</div> } .into_any(),`) — a união ingênua corta o fechamento. Inspecionar o resultado com print antes de commitar.
- Conflito real de conteúdo (mesmo elemento editado por duas frentes, ex.: labels a11y + campo novo): escrever a versão combinada à mão.
- `Cargo.lock`: `git checkout --ours Cargo.lock` e deixar o cargo regenerar (`cargo metadata`) — nunca resolver lock à mão.
- Rodar testes/clippy/check wasm no resultado integrado (script único em background com log), só então atualizar o TRACKRECORD e auditar.
- No TRACKRECORD, marcar como parcial (não ✅) toda task cujo gate numérico do plano não foi atingido, mesmo que o subagente diga "done" (ex.: Lighthouse mobile abaixo da meta, filtros acima do tempo-alvo, auditoria com findings altos abertos).
