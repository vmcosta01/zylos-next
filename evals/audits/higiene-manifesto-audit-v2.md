# Auditoria v2: higiene do manifesto (verificação pós-correção)

**Objeto:** `git log origin/master..HEAD` com 4 commits: `6a027a4` (docs canônicos), `b128be5` (TASKS, DECISIONS, MEMORY e handoffs), `bb6d156` (runbooks e POPs) e `aedacb6` (evals); 41 arquivos.
**Auditor:** agente-auditar (juiz ≠ gerador, contexto-zero, só leitura; instância nova, diferente da auditoria #1). **Data:** 2026-12-01
**Base:** [`higiene-manifesto-audit.md`](./higiene-manifesto-audit.md), que auditou o commit `4e472ba` (reescrito nos 4 commits acima).

**Veredito: CHANGES_REQUIRED.** Os achados exigidos (C1, A1, A2, A3) e o A4 estão resolvidos. A correção do C1 deixou a F14 declarada "fechada" sem a dupla auditoria (NC1), mesma classe de falha do C1. Conserto de duas linhas.

> As correções desta v2 estão no commit seguinte, e a verificação delas, em `higiene-manifesto-audit-v3.md`.

## 1. Método
- Status recontado pelas linhas por tarefa do `docs/TRACKRECORD.md` com `awk` (o TRACKRECORD não foi alterado no objeto).
- Afirmações contra o código: `apps/zylos-cli/src/main.rs` (enum `Commands`, `BotAction`, `cmd_task_cancel`), `apps/zylos-gateway/src/lib.rs`, `apps/zylos-cockpit/Cargo.toml`, `crates/zylos-sandbox/src/executor_wasm.rs`, `docs/PLANO-100.md`.
- Em massa nos 41 arquivos: links relativos (0 quebrados); `ZYLOS_*` adicionadas (nenhuma ausente do código); `zylos-cli <sub>` adicionados (só `aprovacoes` não existe, e agora está declarado como inexistente).
- `gh pr view 80` → `OPEN`.

## 2. Achados da auditoria #1

| Achado | Estado | Prova |
|---|---|---|
| **C1** F22 concluída sem dupla auditoria; Próximo Passo sem ela | **Resolvido** no que foi pedido (ver NC1) | `HANDOFF_F22.md:3-7`, §4 item 5; `MEMORY.md:5-6`; `TASKS.md` Completed; os 7 handoffs têm "Dupla auditoria" no Próximo Passo; `f17-audit.md` e `f22-audit.md` existem e são citados |
| **A1** F13 "10 de 11" | **Resolvido** | `HANDOFF_F13.md:3` e `MEMORY.md:7` dizem 9 de 11; recontagem confirma |
| **A2** `zylos-cli aprovacoes` | **Resolvido** | `HANDOFF_F15.md:40-42`, `TASKS.md:17`, `MEMORY.md:128`; `BotAction::Decidir` em `main.rs:185` |
| **A3** sondas do gateway | **Resolvido** | `ARCHITECTURE.md:192`; `lib.rs:364,374,388` |
| **A4** MEMORY parcial | **Resolvido** | ADRs 013, 014, 044–062; Leptos `csr` (`apps/zylos-cockpit/Cargo.toml:12`); Lições F13–F28; 8 abordagens que falharam; Issues reescrito; link corrigido |
| **A5** commit único | **Resolvido** | 4 commits por grupo |
| **N1** `640px` | **Resolvido** | `DESIGN_SYSTEM.md:107` |
| **N2** Resumo do TRACKRECORD e `docs/estado.md` | Registrado como pendência | `TASKS.md` Next; `MEMORY.md` Issues |
| **N3** F16 no PR #80 | Datada, verdadeira hoje | `gh pr view 80` → OPEN |
| **N5** skills carregadas | NÃO-CONFERÍVEL | — |
| **N6** nome real e caminho no PRD | Não alterado, aguarda o Victor | `PRD.md:34` |

Recontagem: F13 9✅/1🟡/1⬜ · F14 9✅/1🟡 · F15 8✅/1⬜ · F17 9✅ · F19 36✅/5🟡/1➖ · F22 8✅ · F28 6✅/4⬜; total 85 ✅, batendo com MEMORY, TASKS, handoffs e PRD §3.

## 3. Achados novos

### Aviso bloqueante
**NC1.** `TASKS.md:25` ("A dependência (F14) fechou no #64") e `HANDOFF_F28.md:32` declaram a F14 fechada, mas ela está 🔵 no TRACKRECORD (14.8 🟡, aceite da aba Livro desmarcado), sem `f14-audit*.md`, e o próprio `HANDOFF_F14.md:3` diz que não está fechada.

### Avisos
- **NA1.** ADR-058 dá a licença do jina-v2 como decidida ("ok para uso pessoal"), enquanto TASKS e HANDOFF_F22 a tratam como pendente de decisão do Victor.
- **NA2.** PRD §3 ("F22: 8 de 8 ✅") e EVALUATION ("Meta Cumprida") não trazem as ressalvas da f22-audit; nenhum doc canônico cita a licença não comercial.

### Notas
- **NN1.** AGENTS.md usa `faseN-audit.md`; os relatórios novos usam `fN-audit.md`.
- **NN2.** Hashing com 54,5% (ADR-058, medida inicial) e 53,5% (CI do #62); ambos têm fonte.
- **NN3.** A auditoria #1 aponta para o commit `4e472ba`, fora do histórico.
- **NN4.** `MEMORY.md:44` ainda cita "Master Plan v3.0" (pré-existente).

## 4. Veredito
**CHANGES_REQUIRED.** Para APPROVED: corrigir NC1; recomendado NA1 e NA2.
