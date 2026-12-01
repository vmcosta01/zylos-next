# HANDOFF F15 — Aprovação única

> **Handoff parcial.** A fase não está fechada no [TRACKRECORD](../TRACKRECORD.md): 8 de 9 tarefas ✅.
> Falta **15.8** (⬜, aprovação fora do cockpit) e 2 aceites: "uma fila e aliases antigos com cabeçalho
> Deprecation" e "contador de pendentes igual no cockpit, CLI e desktop".
> O "Resumo por fase" do TRACKRECORD ainda diz 0 ✅ para o F15; as linhas de tarefa dizem 8.

**Data:** 2026-12-01 · **Base:** `master` em `69c6add` (revisto após o #80 em `82a7f56`) · **Plano:** [PLANO-100, F15](../PLANO-100.md)
· **ADR:** [ADR-014](../ADR-014-aprovacao-canonica.md) · **Quadro:** [TASKS.md](../../TASKS.md)

## 1. Contexto Aprovado

- ✅ no TRACKRECORD, com auditoria por testes (a coluna Auditoria cita testes do crate, de rota e do
  cockpit e "Rust: ok"; não cita run de CI):
  - [#77](https://github.com/vmcosta01/zylos-next/pull/77): 15.1 tipo canônico `ApprovalRequest` com tenant,
    dono, execução, passo, hash, motivos, nível, canal e `decidido_por`; 15.2 `zylos-hitl` fora do workspace,
    política em `zylos_approval::politica`; 15.3 `zylos-live-comm::approval` só com eventos; 15.4 rotas
    `/aprovacoes` com aliases `Deprecation`/`Link`; 15.9 `approval_hash.rs` removido.
  - [#79](https://github.com/vmcosta01/zylos-next/pull/79): 15.4 remediações do Sentinela na caixa única;
    15.5 regras lembradas (escopo, alvo, validade, revogação com histórico); 15.6 prazo, lembrete e expiração
    (`negar`/`parar`) que sobrevive a reinício; 15.7 lote por hash de equivalência.
- Aceite marcado: um só `struct ApprovalRequest` (`crates/zylos-approval/tests/arquitetura.rs`).
- Não há relatório de fase em `evals/audits/` para o F15, e o log cronológico do TRACKRECORD não tem entrada
  para #77 e #79.

## 2. Artefatos Gerados

- `crates/zylos-approval/src/schema.rs`, `politica.rs`, `regras.rs`, `store.rs`
- `crates/zylos-approval/tests/arquitetura.rs`
- `crates/zylos-live-comm/src/approval.rs`
- `crates/zylos-pensar/src/bots.rs` (`[aprovacao] prazo_minutos`, `ao_expirar`)
- `apps/zylos-gateway/src/approvals_api.rs` (rotas e a vigia `iniciar_vigia`), `apps/zylos-gateway/src/caixa_aprovacoes.rs`
- [docs/ADR-014-aprovacao-canonica.md](../ADR-014-aprovacao-canonica.md) (seção "Situação (F15)")

## 3. Blockers Conhecidos

- **15.8** pede Telegram com botões e link assinado de uso único, e exige que o usuário do canal esteja
  vinculado a um `dono`. A identidade (`tenant`, `dono`, papéis) do **F16** já está no `master` pelo
  [#80](https://github.com/vmcosta01/zylos-next/pull/80) (`82a7f56`), então a dependência técnica está
  resolvida; o F16 ainda não tem a dupla auditoria.
- **Aceite do contador** envolve o desktop (F19) e a CLI. O plano cita `zylos-cli aprovacoes`, mas **esse
  subcomando não existe**: não está no enum `Commands` de `apps/zylos-cli/src/main.rs`. O aceite exige
  construí-lo. Nada registrado ainda.

## 4. Próximo Passo Esperado

1. Implementar 15.8 sobre a identidade do F16 (canais com vínculo a `dono`) com teste de Telegram falso.
2. Auditar os 2 aceites abertos com execução real (fila única com aliases; mesmo número de pendentes no
   cockpit, na CLI e no desktop) e registrar no TRACKRECORD.
3. Construir o subcomando `zylos-cli aprovacoes` (lista e contador de pendentes); sem ele o aceite do
   contador não fecha.
4. Corrigir o "Resumo por fase" e acrescentar o log de #77/#79 no TRACKRECORD.
5. **Dupla auditoria:** rodar a auditoria adversarial `f15-audit.md` e, depois das correções, a isolada
   `f15-audit-v2.md`. A fase só fecha com as duas **APPROVED** em `evals/audits/`, citadas neste handoff.

## 5. Perguntas Abertas

- A auditoria dos ✅ do F15 por testes, sem run de CI citado, basta pela regra 2 do TRACKRECORD? [VERIFICAR]
- Como o usuário de um canal (Telegram, e-mail) se vincula a um `dono` do F16? O plano não detalha. [VERIFICAR]
