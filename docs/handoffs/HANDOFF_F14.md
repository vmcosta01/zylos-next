# HANDOFF F14 — Governança no laço do agente

> **Handoff parcial.** A fase não está fechada no [TRACKRECORD](../TRACKRECORD.md): 9 de 10 tarefas ✅.
> Falta **14.8** (🟡, API e cockpit do livro: conferência visual no navegador) e o aceite
> "Aba Livro de Evidências mostra entradas após uma execução".

**Data:** 2026-12-01 · **Base:** `master` em `69c6add` (revisto após o #80 em `82a7f56`) · **Plano:** [PLANO-100, F14](../PLANO-100.md)
· **Quadro:** [TASKS.md](../../TASKS.md) · **Memória:** [MEMORY.md](../../MEMORY.md)

## 1. Contexto Aprovado

- 14.1 a 14.7, 14.9 e 14.10 ✅ no [#64](https://github.com/vmcosta01/zylos-next/pull/64): auditoria registrada
  pelo CI run 270 (`4309d66`, 18 de 18 jobs) mais testes locais e caos; merge em `9742beb` com o run 286
  (20 de 20).
- O que isso cobre: trait `Governanca` chamada antes e depois de cada ferramenta; perfil `envia_para_fora`;
  egress real (chaves, segredos do operador por hash, CPF/CNPJ, cartão, e-mail, telefone, IBAN); livro de
  evidências persistente com chave Ed25519 no cofre; uma entrada por chamada; rastro ligado à evidência;
  detector de injeção; CLI `zylos-cli evidencias`; verificador independente `zylos-verificar`.
- Aceites marcados: egress no laço com catálogo classificado; nenhuma chamada sem entrada no livro
  (11 jornadas E2E); livro sobrevive a reinício e `kill -9`.
- Não há relatório de fase em `evals/audits/` para o F14.

## 2. Artefatos Gerados

- `crates/zylos-agente/src/governanca.rs`
- `crates/zylos-egress/src/varredura.rs`, `crates/zylos-egress/src/injecao.rs`
- `apps/zylos-gateway/src/livro.rs` (banco em `~/.zylos/evidencias.db` ou `ZYLOS_EVIDENCIAS_DB`)
- `crates/zylos-independent-verifier` (binário `zylos-verificar`)
- `docs/ferramentas.md` (coluna "sai (egress)")
- PR: [#64](https://github.com/vmcosta01/zylos-next/pull/64)

## 3. Blockers Conhecidos

- **14.8:** a conferência visual da aba no navegador não foi feita (sem `trunk` no ambiente da época). API e
  build do cockpit verdes no run 270.
- **Desvio do plano (14.7):** o detector ficou no `zylos-egress`, não no `zylos-agent-shield`
  ([ADR-062](../../DECISIONS.md)).

## 4. Próximo Passo Esperado

1. Subir gateway e cockpit, rodar uma execução com ferramenta e abrir a aba do livro: conferir entradas,
   "Verificar cadeia", exportar e selos. Registrar a evidência (print ou E2E) no TRACKRECORD.
2. Marcar 14.8 ✅ e o aceite no TRACKRECORD.
3. **Dupla auditoria:** rodar a auditoria adversarial `f14-audit.md` e, depois das correções, a isolada
   `f14-audit-v2.md`. A fase só fecha com as duas **APPROVED** em `evals/audits/`, citadas neste handoff.

## 5. Perguntas Abertas

- A conferência visual pode ser um teste de navegador automatizado (como o E2E Chrome do F22) em vez de
  manual? [VERIFICAR]
