# Estado e pendências do MEMORY.md em 2026-12-01

> Guardado só como histórico. O andamento de hoje está no [TRACKRECORD](../TRACKRECORD.md).

## Estado Atual (2026-12-01)
- **Plano em vigor:** [docs/PLANO-100.md](../../docs/PLANO-100.md) (fases F13 a F28; o TRACKRECORD tem 199 linhas de tarefa, com a 22.9 nova). Andamento, evidência e auditoria de cada tarefa: [docs/TRACKRECORD.md](../../docs/TRACKRECORD.md) (fonte única). Quadro: [TASKS.md](../../TASKS.md). Base: v1.0.0 (tag `v1.0.0`; plano anterior [docs/PLANO.md](../../docs/PLANO.md), F0 a F12).
- **Nenhuma fase do plano 100% está concluída pelo AGENTS.md** (exige `fN-audit.md` e `fN-audit-v2.md` APPROVED em `evals/audits/`).
- **F22:** 8 de 9 tarefas ✅ (22.9 ⬜, modelo local rápido em CPU sem AVX-512, achado no #80) e os 2 aceites marcados no TRACKRECORD ([#62](https://github.com/vmcosta01/zylos-next/pull/62); 88,0% no top 5), mas a auditoria #1 ([evals/audits/f22-audit.md](../../evals/audits/f22-audit.md)) deu CHANGES_REQUIRED e falta a v2. Avisos abertos: 22.8 sem vigia de pasta, fatiamento em caracteres e não em tokens, licença não comercial do jina-v2 (mantido por decisão do Victor em 2026-12-01; trocar antes de uso comercial).
- **F17:** as 9 tarefas estão ✅, mas falta o aceite no desktop, e a auditoria #1 ([evals/audits/f17-audit.md](../../evals/audits/f17-audit.md)) deu CHANGES_REQUIRED: C1 aceite sem prova, A1 `expect()` em `executor_wasm.rs`, A2 "12 casos" no WASM que são 11.
- **Fases com entrega mas ainda abertas:** F13 (10 de 11 ✅ desde o merge do #80: 13.7 fechou com o run 46595741008 e os 10 modelos da GhostCLI verdes, em 11 jobs porque o glm-5.3-flash roda em 2 modos; falta 13.11, e o aceite do noturno segue desmarcado), F14 (9 de 10; 14.8 espera a conferência visual), F15 (8 de 9; falta 15.8 e 2 aceites), F19 (36 de 42; 5 🟡, 19.D4 ➖), F28 (28A 6 de 6; 28B 0 de 4). Handoffs parciais em [docs/handoffs/](../../docs/handoffs/) (`HANDOFF_F13.md` a `HANDOFF_F28.md`).
- **F16:** 16.1 a 16.9 e os 3 aceites ✅ no TRACKRECORD, mergeado no `master` pelo [#80](https://github.com/vmcosta01/zylos-next/pull/80) (`82a7f56`). Não está concluída pelo AGENTS.md até `f16-audit.md` e `f16-audit-v2.md` saírem APPROVED. Ver [HANDOFF_F16](../../docs/handoffs/HANDOFF_F16.md).
- **Não iniciadas:** F18, F20, F21, F23, F24, F25, F26, F27.
- **Regras em vigor:** tudo em Rust ([ADR-044](../../DECISIONS.md)); ✅ só com auditoria por execução real (regra 2 do TRACKRECORD); as 13 decisões da seção 9 do plano aplicadas pela recomendação (ADR-045 a ADR-057).
- **Atenção:** o "Resumo por fase" do TRACKRECORD está atrás das linhas de tarefa (depois do merge do #80: tabela com total 62, cabeçalho com 56 de 198; as linhas somam 95 ✅ de 199; e o resumo marca a F16 ✅, quando deveria ficar 🔵 até a dupla auditoria). [`docs/estado.md`](../../docs/estado.md) e a tabela do `README.md` ainda descrevem F14, F17 e F22 como não feitos e dizem que "execuções não são isoladas por tenant" (`README.md:22`, `docs/estado.md:15`). Confira nas linhas de tarefa, não nos resumos.
- **Histórico:** relatórios, handoffs e auditorias das fases antigas estão em `docs/historico/`. Os relatórios de engenharia reversa de concorrentes comparavam com o CÓRTEX, não com o zylos-next: use só a descrição de cada concorrente.

## Issues Conhecidos
- [ ] **Resumo atrasado no TRACKRECORD:** depois do merge do #80, a tabela do resumo diz total 62 e o cabeçalho diz 56 de 198, mas as linhas de tarefa somam 95 ✅ de 199. O resumo marca a F16 ✅, e ela deve voltar a 🔵 até `f16-audit.md` e `f16-audit-v2.md` saírem APPROVED. Não há log de #77, #79 e #80.
- [ ] **[`docs/estado.md`](../../docs/estado.md) e a tabela do README desatualizados:** ainda dizem que governança (F14), execução sem Docker (F17) e RAG semântico (F22) não estão feitos, e que "execuções não são isoladas por tenant" (`README.md:22`, `docs/estado.md:15`), o que deixou de valer com o #80.
- [ ] **Achados da auditoria F17** ([f17-audit.md](../../evals/audits/f17-audit.md), CHANGES_REQUIRED): C1 aceite no desktop sem prova; A1 `expect()` em produção em `crates/zylos-sandbox/src/executor_wasm.rs`; A2 "12 casos ok" no WASM que são 11; A3 Docker e Podman sem reprodução independente.
- [ ] **Achados da auditoria F22** ([f22-audit.md](../../evals/audits/f22-audit.md), CHANGES_REQUIRED): A1 22.8 sem vigia de pasta; A2 fatiamento em caracteres e não em tokens, sem desvio registrado; A3 ajuste feito no próprio conjunto do aceite; A4 licença não comercial do jina-v2 (decidida em 2026-12-01: mantém para uso pessoal).
- [ ] **`zylos-cli aprovacoes` não existe**, mas o aceite do F15 o cita.
- [ ] 10 testes de `screen_share` falham no Windows por usarem `Command::new("echo")` (log do TRACKRECORD, 2026-11-29).

Antigos (Fase 0):
- [x] Benchmarks de performance executados para ContextGraph (add_node 189µs, get_node 1.55µs, query_scope 73µs, neighbors 39µs) — VectorStore search (56ms/10k) e Rerank (10.3ms/1k) completos ✅
- [ ] Task 0.1.5 (Contrato de comunicação A2A/MCP) adiada para Fase 5 (LIVE_COMMUNICATION)

## Próximo Passo Imediato
Seguir a ordem do PLANO-100 (seção 0) a partir do [TASKS.md](../../TASKS.md): dupla auditoria da F16 (mergeada no #80; ver [HANDOFF_F16](../../docs/handoffs/HANDOFF_F16.md)); fechar o F15 (15.8 e os 2 aceites); depois F27A e F18. Em paralelo: F28B (começar antes de a F14 fechar é decisão do Victor), 13.11 e os itens 🟡 do F19. Ponto de partida: [docs/handoffs/HANDOFF_F15.md](../../docs/handoffs/HANDOFF_F15.md).
