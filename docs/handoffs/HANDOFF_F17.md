# HANDOFF F17 — Executar código sem Docker

> **Handoff parcial. A fase NÃO está concluída.** As 9 tarefas estão ✅ no [TRACKRECORD](../TRACKRECORD.md),
> mas o aceite "Windows sem Docker: média com Python funciona de ponta a ponta" está desmarcado, com a nota
> **"Falta no desktop (depende do F19)"**. A auditoria #1
> ([evals/audits/f17-audit.md](../../evals/audits/f17-audit.md)) deu **CHANGES_REQUIRED**, e falta a
> `f17-audit-v2.md`.

**Data:** 2026-12-01 · **Base:** `master` em `69c6add` (revisto após o #80 em `82a7f56`) · **Plano:** [PLANO-100, F17](../PLANO-100.md)
· **Quadro:** [TASKS.md](../../TASKS.md) · **Memória:** [MEMORY.md](../../MEMORY.md)

## 1. Contexto Aprovado

- [#60](https://github.com/vmcosta01/zylos-next/pull/60): 17.1 trait `Executor` e escada; 17.2 Docker e Podman
  (12 casos em cada, segundo o TRACKRECORD); 17.3 Python em WASM (CPython 3.12 WASI, hash conferido);
  17.4 JS em WASM (QuickJS-ng); 17.5 `codigo.executar_wasm`; 17.7 escolha e aviso; 17.8 `zylos-cli doutor` e
  `GET /api/v1/sistema/executores`; 17.9 artefatos de entrada e saída. Auditoria registrada: build, `cargo test`
  e execução real no Linux.
- 17.6 WSL2: auditado no Windows real do Victor (isolamento 6/6); bug do SIGKILL corrigido em
  [#63](https://github.com/vmcosta01/zylos-next/pull/63).
- Aceite marcado: `zylos-cli doutor` explica cada executor.
- Auditoria #1 ([f17-audit.md](../../evals/audits/f17-audit.md), 2026-12-01, Windows sem Docker):
  **CHANGES_REQUIRED**. Achados:
  - **C1:** o aceite 1 ("no desktop") não tem prova. O E2E do desktop não exercita `codigo.executar`, e a
    "média com Python" pelo gateway aparece só como execução avulsa, sem teste que fique.
  - **A1:** `expect()` em código de produção, contra o AGENTS.md: `crates/zylos-sandbox/src/executor_wasm.rs`
    (`Engine::new(...)` e a thread do relógio, dentro de `motor()`). Se falhar, o processo entra em pânico em
    vez de devolver `ErroExecucao`.
  - **A2:** os "12 casos ok" no WASM são 11. O caso 12 (Bash) só roda quando o executor suporta Bash, e o WASM
    não suporta; mesmo assim o teste imprime "12 casos ok". O 17.3 do TRACKRECORD repete a contagem.
  - Outros: A3 (Docker e Podman sem reprodução independente), N1 (cache `.cwasm` carregado com `unsafe` sem
    conferir integridade), C2 (faltavam os artefatos da auditoria dupla).
- Decisões: WSL fora da escada padrão ([ADR-060](../../DECISIONS.md)); `python.wasm` baixado na primeira vez
  ([ADR-052](../../DECISIONS.md)).

## 2. Artefatos Gerados

- `crates/zylos-sandbox/src/executor.rs`, `executor_conteiner.rs`, `executor_wasm.rs`, `executor_wsl.rs`
- `crates/zylos-sandbox/tests/executores.rs`
- `zylos-cli sandbox preparar-wsl` e `zylos-cli doutor`
- Ferramentas `codigo.executar`, `codigo.executar_wasm`, `codigo.executar_wsl` (ver `docs/ferramentas.md`)
- [evals/audits/f17-audit.md](../../evals/audits/f17-audit.md) (auditoria #1)
- PRs: [#60](https://github.com/vmcosta01/zylos-next/pull/60), [#63](https://github.com/vmcosta01/zylos-next/pull/63)

## 3. Blockers Conhecidos

- **Aceite no desktop (C1):** falta prova dentro do app desktop no Windows sem Docker. O F19 já tem E2E do app
  instalado no Windows ([#70](https://github.com/vmcosta01/zylos-next/pull/70)), mas esse E2E não chama
  `codigo.executar`.
- Risco baixo anotado (17.6): `/mnt/wsl` visível dentro da distro (sockets do Docker Desktop recusam uid 1000).
- Python em WASM é 3 a 5 vezes mais lento (risco aceito no plano).

## 4. Próximo Passo Esperado

1. **C1:** acrescentar ao E2E do desktop (`apps/zylos-desktop/e2e`) o cenário "calcule a média destes números
   com Python" no Windows sem Docker, conferindo `executor: wasm` e a resposta; registrar no TRACKRECORD e
   marcar o aceite.
2. **A1:** trocar os `expect()` de `executor_wasm.rs` por erro devolvido (`ErroExecucao`).
3. **A2:** fazer o teste dizer quantos casos rodaram de fato por executor e corrigir o "12 casos" do 17.3 no
   TRACKRECORD.
4. **Dupla auditoria:** depois das correções, rodar a auditoria isolada `f17-audit-v2.md`. A fase só fecha com
   `f17-audit.md` e `f17-audit-v2.md` **APPROVED** em `evals/audits/`, citadas neste handoff.

## 5. Perguntas Abertas

- O aceite exige um Windows limpo de verdade ou basta o runner `windows-latest` do E2E? [VERIFICAR]
