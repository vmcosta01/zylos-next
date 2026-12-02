# Task Board — Zylos-Next

Fonte de verdade: [docs/TRACKRECORD.md](docs/TRACKRECORD.md) (status, PR, evidência e auditoria de cada
tarefa do plano [docs/PLANO-100.md](docs/PLANO-100.md), F13 a F28). Este quadro só resume; em caso de
divergência, vale o TRACKRECORD. Atualize este quadro ao fim de cada PR.

**Última atualização:** 2026-12-01, a partir do TRACKRECORD no `master` em `82a7f56` (PR #80).
Ligações: [MEMORY.md](MEMORY.md) · [DECISIONS.md](DECISIONS.md) · handoffs em
[docs/handoffs/](docs/handoffs/) (`HANDOFF_F13.md` a `HANDOFF_F28.md`).

## Next (priorizado)

Ordem tirada da "ordem de execução recomendada" do PLANO-100 (seção 0) e das dependências (seção 5).

- [ ] **F16 — dupla auditoria:** `f16-audit.md` (adversarial) e, depois das correções, `f16-audit-v2.md`
      (isolada), as duas APPROVED. O isolamento por tenant não está garantido até lá: há furos achados na
      leitura do código (controle do computador por REST e WS, barramento `/api/v1/events` e `/api/v1/ws` sem
      tenant). Ver [HANDOFF_F16](docs/handoffs/HANDOFF_F16.md) §3.
- [ ] **F15 — fechar a fase:** 15.8 (aprovação fora do cockpit: Telegram com botões e link assinado de uso
      único; o vínculo do usuário do canal a um `dono` usa a identidade do F16, já no `master` pelo #80) e os 2 aceites abertos ("uma fila e
      aliases antigos com Deprecation"; "contador de pendentes igual no cockpit, CLI e desktop"; o subcomando `zylos-cli aprovacoes` não existe e
      precisa ser construído).
      Ver [HANDOFF_F15](docs/handoffs/HANDOFF_F15.md).
- [ ] **F19 — itens 🟡 sem bloqueio externo:** 19.B8 (conferir o diálogo nativo de pasta no Windows) e os
      7 aceites da fase, todos ainda desmarcados no TRACKRECORD. Ver [HANDOFF_F19](docs/handoffs/HANDOFF_F19.md).
- [ ] **F27A — servidor MCP completo** (27.1 a 27.7) e **F18 — estado persistente e gateway servindo o
      cockpit** (18.1 a 18.8). F27A depende de F15 e F16; F18 depende do F16 (entregue no #80).
- [ ] **F28B — `http.requisitar`, importar OpenAPI, Composio, testar integração** (28.7 a 28.10).
      O que o 28B usa da F14 (o egress, 14.3) está no `master` desde o #64, mas a F14 segue aberta (14.8 🟡,
      sem dupla auditoria); começar o 28B antes de a F14 fechar é decisão do Victor. Ver [HANDOFF_F28](docs/handoffs/HANDOFF_F28.md).
- [ ] **13.11 — migrar `sqlx` 0.8 → 0.9 e `rusqlite` → 0.41+** (SQLite 3.54, RUSTSEC-2026-0459) e tirar a
      exceção do `deny.toml`. Sem dependência.
- [ ] **F17 — corrigir a auditoria #1** ([f17-audit.md](evals/audits/f17-audit.md)): C1 aceite "média com
      Python" no desktop com prova (cenário no E2E do desktop, Windows sem Docker); A1 tirar os `expect()` de
      `executor_wasm.rs`; A2 contagem real de casos no WASM (11, não 12). Ver [HANDOFF_F17](docs/handoffs/HANDOFF_F17.md).
- [ ] **F22 — corrigir a auditoria #1** ([f22-audit.md](evals/audits/f22-audit.md)): 22.8 sem vigia de pasta
      (implementar ou registrar a dependência do F19.B8); registrar o fatiamento em caracteres e o desvio.
      Ver [HANDOFF_F22](docs/handoffs/HANDOFF_F22.md).
- [ ] **Auditoria v2 de F17 e F22:** `f17-audit-v2.md` e `f22-audit-v2.md`, isoladas, depois das correções. Só
      com as duas APPROVED essas fases fecham.
- [ ] **Atualizar o "Resumo por fase" do TRACKRECORD** (depois do merge do #80 a tabela diz total 62 e o
      cabeçalho diz 56 de 198; as linhas de tarefa somam 95 ✅ de 199); trocar o status da F16 no resumo de ✅
      para 🔵 até `f16-audit.md` e `f16-audit-v2.md` saírem APPROVED; acrescentar ao log #77, #79 e #80, que
      ainda não têm entrada.
- [ ] **Atualizar `docs/estado.toml`/`docs/estado.md` e a tabela do README** (ainda dizem que F14, F17 e F22 não
      estão feitos e que "execuções não são isoladas por tenant": `README.md:22`, `docs/estado.md:15`).
- [ ] **19.B7 — pasta grande como coleção de documentos** (dependia do F22, entregue no #62) e conferir o
      soltar nativo no WebView2.

## In Progress (máx. 3)

- [~] **14.8 — API e cockpit do livro de evidências** (🟡, #64). Falta a conferência visual da aba no
      navegador (aceite "Aba Livro de Evidências mostra entradas após uma execução").
      Ver [HANDOFF_F14](docs/handoffs/HANDOFF_F14.md).

## Completed

Só tarefas ✅ no TRACKRECORD. PRs em `https://github.com/vmcosta01/zylos-next/pull/<n>`.

- [x] **F13:** 13.1 a 13.6, 13.8 e 13.9 — [#58](https://github.com/vmcosta01/zylos-next/pull/58)
      (CI run 251, merge `1ac21d8`); 13.10 (tudo em Rust, crate `xtask`) —
      [#61](https://github.com/vmcosta01/zylos-next/pull/61); 13.7 (noturno) — #58 e ajustes em #69, #71, #73,
      #74, #76, #78 e #79, fechado em 2026-12-01 pelo run 46595741008 (os 10 modelos da GhostCLI verdes, em 11 jobs). O
      aceite do noturno ainda está desmarcado no TRACKRECORD. Ver [HANDOFF_F13](docs/handoffs/HANDOFF_F13.md).
- [x] **F16:** 16.1 a 16.9 e os 3 aceites ✅ no TRACKRECORD — [#80](https://github.com/vmcosta01/zylos-next/pull/80)
      (merge `82a7f56`). **A fase não está concluída pelo AGENTS.md** até `f16-audit.md` e `f16-audit-v2.md`
      saírem APPROVED (ver Next). Ver [HANDOFF_F16](docs/handoffs/HANDOFF_F16.md).
- [x] **F14:** 14.1 a 14.7, 14.9 e 14.10 — [#64](https://github.com/vmcosta01/zylos-next/pull/64)
      (CI run 270; merge `9742beb` com run 286).
- [x] **F15:** 15.1 a 15.4 e 15.9 — [#77](https://github.com/vmcosta01/zylos-next/pull/77); 15.4 (Sentinela),
      15.5, 15.6 e 15.7 — [#79](https://github.com/vmcosta01/zylos-next/pull/79).
- [x] **F17:** 17.1 a 17.9 — [#60](https://github.com/vmcosta01/zylos-next/pull/60); 17.6 auditada no Windows
      com WSL — [#63](https://github.com/vmcosta01/zylos-next/pull/63). (Aceite do desktop ainda aberto;
      [f17-audit.md](evals/audits/f17-audit.md) deu CHANGES_REQUIRED.)
- [x] **F19:** 36 de 42 — lote 1 [#59](https://github.com/vmcosta01/zylos-next/pull/59), lotes 2 a 5
      [#67](https://github.com/vmcosta01/zylos-next/pull/67), lote 6 [#68](https://github.com/vmcosta01/zylos-next/pull/68),
      E2E no Windows [#70](https://github.com/vmcosta01/zylos-next/pull/70), lote 8
      [#72](https://github.com/vmcosta01/zylos-next/pull/72), controle do computador
      [#75](https://github.com/vmcosta01/zylos-next/pull/75).
- [x] **F22:** 22.1 a 22.8 e os 2 aceites ✅ no TRACKRECORD —
      [#62](https://github.com/vmcosta01/zylos-next/pull/62) (88,0% no top 5;
      [evals/rag/RESULTADO.md](evals/rag/RESULTADO.md)). **A fase não está concluída pelo AGENTS.md:**
      [f22-audit.md](evals/audits/f22-audit.md) deu CHANGES_REQUIRED e falta a v2 (ver Next).
- [x] **F28A:** 28.1 a 28.6 — [#57](https://github.com/vmcosta01/zylos-next/pull/57).
- [x] **Base:** F0 a F12 do plano anterior ([docs/PLANO.md](docs/PLANO.md)) = versão 1.0.0 (tag `v1.0.0`),
      ver o [CHANGELOG](CHANGELOG.md); fases 0 a 7C da numeração antiga em `docs/historico/`.

## Blocked

- [!] **19.A3 — ciclo de vida do sidecar** (🟡): falta a rota `POST /sistema/encerrar`. Depende do **F18.7**.
- [!] **19.A4 — usar gateway já em execução** (🟡): falta o arquivo escrito pelo serviço. Depende do **F20**.
- [!] **19.D5 — macOS assinado e notarizado** (🟡): depende da **conta Apple Developer** (não comprada).
- [!] **19.E1 — segredo do atualizador**: a tarefa está ✅, mas o Victor precisa salvar a chave privada como
      segredo `TAURI_SIGNING_PRIVATE_KEY` e apagar o arquivo entregue. Depende do **Victor**.
- [!] **F28 — aceite "Ollama em outro PC da rede sem chave"**: falta confirmar com um Ollama real no PC do
      Victor (o Hugging Face e o registro do Ollama são bloqueados no ambiente de nuvem). Depende do **Victor**.
- [ ] **Reordenador com licença comercial (antes de qualquer uso comercial):** o jina-v2 (CC-BY-NC-4.0) fica
      como padrão por decisão do Victor (2026-12-01, ADR-058). Os candidatos Apache/MIT (ex.: bge-reranker-v2-m3)
      travaram no tract; resolver isso e medir de novo nas 200 perguntas (meta 85%).
- [!] **13.7 com OpenAI/Anthropic diretos**: as contas estavam sem crédito; o Victor decidiu que Claude e GPT
      vêm pela GhostCLI. Os segredos `ZYLOS_TESTE_*_KEY` ficam opcionais.
- [!] **Daemon: `POST /soar/events` sem autenticação** em `apps/zylos-daemon`, protegido só pelo `local_guard`
      (nota N5 de [higiene-manifesto-audit-f16-v3.md](evals/audits/higiene-manifesto-audit-f16-v3.md)). Tratar na
      **F20** (daemon real) ou na **F26** (revisão de segurança dirigida, 26.4). Depende do F18 (via F20).
- [!] **F20 — Daemon** (depende do F18) · **F21 — SOAR** (depende de F14 e **F15**) · **F23 — Cockpit sem
      casca** (depende do F18) · **F24 — crates órfãos** (depende de F14 a **F16**).
- [!] **F27B/C — agentes de código, ACP e A2A**: dependem do F27A. Aceites do F27 exigem testes manuais no PC
      do Victor (Claude Code, Codex, Zed reais).
- [!] **26.9 — Release 2.0 (tag `v2.0.0`)**: a sessão não consegue enviar tags; fica para o Victor, no fim.

## Backlog

- [ ] **F25 — Superioridade sobre os concorrentes** (25.1a a 25.1n, 25.2, 25.3). Depende de F14 a F19.
      Inclui o que o CHANGELOG da 1.0 deixou para depois: sessões com login no rastreador (25.1a), otimizador
      de prompt e minerador de skills (25.1e), iOS nos testes de app (25.1g, por último), Discord e WhatsApp
      nativos (25.1k) e tokens por tarefa ≤ LangGraph (25.2).
- [ ] **F26 — Qualidade, segurança e release 2.0** (26.1 a 26.9). Depende de todas.
- [ ] **19.D4 — assinatura de código no Windows** (➖): fora do escopo por decisão do Victor (2026-11-29) até
      o sistema deixar de ser só para ele ([ADR-045](DECISIONS.md)).
- [ ] **Fora do plano** (PLANO-100, seção 8): SSR do cockpit (reavaliar se o tempo até interativo do 23.7
      não bater a meta); clientes nativos de Feishu e WeChat (webhook genérico até haver pedido).
