# Auditoria: higiene do manifesto (commit 4e472ba)

**Objeto:** `git diff origin/master...HEAD` no branch `claude/project-thread-04vq5z` (um commit, `4e472ba`, 38 arquivos, +3502/−1194, sobre `origin/master` = `69c6add`). Depois desta auditoria o objeto foi reescrito em 4 commits (`6a027a4..aedacb6`, achado A5) com as correções; o `4e472ba` não está no histórico do branch.
**Auditor:** agente-auditar (juiz ≠ gerador, contexto-zero, só leitura). **Data:** 2026-12-01
**Veredito: CHANGES_REQUIRED** — 1 crítico e 5 avisos. Quase todas as amostras de código batem; o problema está no que os documentos declaram sobre "pronto" e em contagens.

> Auditoria #1. As correções e a verificação pós-correção ficam em `higiene-manifesto-audit-v2.md`.

## 1. Método

1. **O que a mudança precisa cumprir**, derivado de `docs/CONCEITOS-DESENVOLVIMENTO-IA.md` e `AGENTS.md`: seções obrigatórias do PRD (#1), ARCHITECTURE (#2), DESIGN_SYSTEM (#3), TESTING (#6), MEMORY/TASKS/DECISIONS (#7), HANDOFF (#8), APP_FLOW (#18), DoD e Out of Scope (#20), PROJECT_STRUCTURE (#21), EVALUATION (#22); documentação viva (#17); Git com commits pequenos (#15); e a regra do AGENTS.md "NUNCA declarar fase concluída sem ambos os relatórios APPROVED em `evals/audits/`".
2. **Fonte de status:** recontagem das linhas por tarefa do `docs/TRACKRECORD.md` (não o "Resumo por fase", que está atrasado).
3. **Afirmações contra o código:** `cargo metadata --no-deps` com cálculo próprio de alcance; grep de rotas, testes, variáveis de ambiente e subcomandos da CLI; leitura de `.github/workflows/*.yml`, CSS, `deny.toml` e `Cargo.toml`.
4. **Verificações em massa:** links relativos de todos os arquivos alterados; todas as `ZYLOS_*` citadas; todos os `zylos-cli <sub>` citados; todas as rotas `/api/v1/...` citadas.
5. **Estado externo:** `gh pr view 80`, só leitura.

Rótulos: **[observado]** = rodado ou lido agora; **[apenas-crido]** = não serve de base de veredito.

## 2. Amostras conferidas

| Doc (afirmação) | Onde conferi | Resultado |
|---|---|---|
| ARCHITECTURE §1: gateway em `127.0.0.1:3000`, `ZYLOS_LISTEN` | `apps/zylos-gateway/src/config.rs:77,174` | ✅ [observado] |
| ARCHITECTURE §1 / SECURITY §3.4: ordem das camadas local_guard → CORS → rate limit → log → security_headers → sentinel → token_processo → api_auth | `apps/zylos-gateway/src/lib.rs:565-629` | ✅ ordem exata |
| ARCHITECTURE §2.2/§2.3, PROJECT_STRUCTURE §3: 33 crates usados e 22 sem dono | `cargo metadata --no-deps` + alcance calculado | ✅ listas idênticas |
| PROJECT_STRUCTURE: 64 pacotes, 55 em `crates/` | `meta.json` | ✅ |
| PROJECT_STRUCTURE §4: dependências diretas de cli, desktop, cockpit, daemon, agente e ferramentas | `deps.mjs` | ✅ (sandbox e rag também opcionais em ferramentas; detalhe menor) |
| ARCHITECTURE §5: "fora de `/api/v1` só `GET /gateway/health`" | `lib.rs:362-390` | ❌ também existem `/gateway/ready` e `/gateway/live` |
| ARCHITECTURE: sem endpoint Prometheus | grep `/metrics`/prometheus | ✅ |
| SECURITY: exceções RUSTSEC-2026-0459/0543/0620 | `deny.toml:15-19` | ✅ |
| SECURITY: `local_guard` sem variável que o desligue; 403 para Host fora de localhost | `local_guard.rs` | ✅ |
| SECURITY: decisão conferida no socket (loopback), 503 de fora, `ZYLOS_APROVACAO_LOCAL` | `api_auth.rs:47,198-202,254` | ✅ |
| SECURITY: lista de rotas de decisão | `api_auth.rs` ~l.100-160 | ✅ |
| SECURITY: papéis `admin/editor/viewer/service_account`; `/auth/register` 501; `/auth/login` 503 sem segredo | `auth_api.rs:32,165,209` | ✅ |
| SECURITY: TTL 15 min, máximo 24 h | `crates/zylos-auth/src/tokens.rs:24,70` | ✅ |
| PRD: binário `zylos-desktop` | `tauri.conf.json` `mainBinaryName` | ✅ |
| PRD §3 #13: `POST /api/v1/mcp` | `mcp_servidor_api.rs:25` | ✅ |
| PRD §4: e5-large 77% sozinho, 88% com reordenador | `crates/zylos-rag/src/embeddings_onnx.rs:81,594` | ✅ |
| PRD/SECURITY/TASKS/MEMORY: F16 no PR #80, aberto | `gh pr view 80` → OPEN | ✅ hoje (afirmação datada, ver N3) |
| EVALUATION §1: 25 docs, 200 perguntas, 634 pedaços, 88,0%/60,0%/0,712, 24 fora do top 5 | `evals/rag/corpus`, `perguntas.jsonl`, `RESULTADO.md` | ✅ |
| EVALUATION §2: 1,98 ms × 10,3 ms; F1 0,977; crawl4AI 0.9.6 | `docs/benchmarks/README.md:15,32-34,77,81` | ✅ |
| EVALUATION/TESTING: teste falha abaixo de 85%; `ZYLOS_EXIGIR_MODELO=1` nos jobs `rag-*` | `crates/zylos-rag/tests/avaliacao.rs:226-276`; `ci.yml` | ✅ |
| TESTING §1: 14 nomes de teste citados | grep `fn <nome>` | ✅ todos existem |
| TESTING §2: crates do `test-windows`, `fail_ci_if_error: false`, MSRV 1.82, cron `0 6 * * *`, runner `zylos-noturno` | `ci.yml`; `noturno.yml` | ✅ |
| TESTING: 11 jornadas E2E; 7 testes em `computador/regras.rs` | `tests/zylos-e2e/src/jornadas.rs`; `regras.rs` | ✅ |
| DESIGN_SYSTEM §1: tokens OKLCH, raios, sombras, `.skeleton-card` | `styles/design-tokens.css`, `styles/base.css` | ✅ |
| DESIGN_SYSTEM §1.8: media queries usadas | `@media` em `styles/*.css` | ❌ menor: falta `640px` (`base.css:1084`) |
| APP_FLOW: caminhos de componentes e símbolos | `apps/zylos-cockpit/src/components/*` | ✅ |
| APP_FLOW: SSE em `/api/v1/events`, `fetch_health` | `apps/zylos-cockpit/src/app.rs:68,472` | ✅ |
| DECISIONS ADR-058, ADR-060, ADR-062 | TRACKRECORD; `zylos-ferramentas/src/codigo.rs:33`; `zylos-egress/src/injecao.rs:13` | ✅ |
| HANDOFF_F19: 36 ✅ / 5 🟡 / 1 ➖; números do 19.F5/19.G2 | recontagem; TRACKRECORD | ✅ |
| HANDOFF_F15: 8 de 9; `approval_hash.rs` removido; log sem #77/#79 | recontagem; `test -f`; grep | ✅ |
| HANDOFF_F13 / MEMORY: "10 de 11 tarefas ✅" | recontagem: F13 = 9 ✅, 1 🟡, 1 ⬜ | ❌ **são 9 de 11** |
| POP trocar modelo: rotas, corpo, variáveis, tamanhos | `documentos_api.rs`; `zylos-rag/src/lib.rs:323`; `zylos-cli/src/main.rs:316-318` | ✅ |
| POP/runbook de aprovação: rotas `/aprovacoes/*` e corpo | `approvals_api.rs` | ✅ |
| Todas as `ZYLOS_*` citadas no diff | grep em apps, crates, xtask, examples, tests, .github | ✅ nenhuma ausente |
| Todos os `zylos-cli <sub>` citados | enum `Commands` em `apps/zylos-cli/src/main.rs` | ⚠️ **`aprovacoes` não existe** e o HANDOFF_F15 o cita sem dizer isso |
| Links relativos nos 38 arquivos | `links.mjs` | 1 quebrado (`MEMORY.md:94` → `./IMPLEMENTATION_PLAN.md`), já existia antes |
| 5 seções obrigatórias nos 7 handoffs (#8) | grep dos títulos | ✅ |

## 3. Achados

### Crítico
**C1. HANDOFF_F22 e MEMORY declaram F22 concluída sem a dupla auditoria que o AGENTS.md exige, e o handoff manda o próximo agente não fazer nada.** `docs/handoffs/HANDOFF_F22.md:3` ("Status: fechada"), `:35` ("Nenhum trabalho obrigatório na fase"); `MEMORY.md:5`; `TASKS.md` Completed. O mesmo vale para os handoffs parciais (F13, F14, F15, F17, F19, F28): o "Próximo Passo Esperado" nunca inclui a dupla auditoria. Conserto: F22 "não concluída pelo AGENTS.md até `f22-audit.md` e `f22-audit-v2.md` APPROVED"; dupla auditoria no Próximo Passo de todos os handoffs.

### Avisos
- **A1.** `HANDOFF_F13.md:3` e `MEMORY.md:6` dizem "10 de 11 tarefas ✅"; são 9 ✅, 1 🟡, 1 ⬜.
- **A2.** `HANDOFF_F15.md` §3 cita `zylos-cli aprovacoes`, que não existe no enum `Commands`; o aceite exige construir o subcomando.
- **A3.** `ARCHITECTURE.md:192` omite `/gateway/ready` e `/gateway/live`.
- **A4.** MEMORY.md atualizado só em parte: "Decisões Tomadas" para no ADR-007; "Leptos SSR" contradiz o cockpit `csr`; "Issues Conhecidos" é da Fase 0; "Lições" e "Abordagens que Falharam" não cobrem F13–F28; link `./IMPLEMENTATION_PLAN.md` quebrado.
- **A5.** Um commit só com 38 arquivos (conceito #15); dava para separar em 4 grupos.

### Notas
- **N1.** DESIGN_SYSTEM §1.8 sem o `640px`.
- **N2.** "Resumo por fase" do TRACKRECORD e `docs/estado.md` seguem atrasados; merecem tarefa própria.
- **N3.** F16 "no PR #80" é afirmação datada e envelhece no merge.
- **N4.** "Cinco apps", mas o alcance também passa por `zylos-desktop-e2e`; o resultado não muda.
- **N5.** Não conferível: se as skills documentais foram carregadas antes de escrever.
- **N6.** O PRD (Persona 1) grava o nome real e o caminho local do usuário; confirmar se é intencional.

## 4. Veredito
**CHANGES_REQUIRED.** No que tem lastro em código, a mudança está boa (mais de 30 amostras batem). Bloqueia o C1. Para APPROVED na v2: corrigir C1, A1, A2 e A3; reescrever o MEMORY.md (A4) ou declarar a atualização parcial como Out of Scope explícito.
