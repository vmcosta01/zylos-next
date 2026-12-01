# HANDOFF F13 — Fundação contínua

> **Handoff parcial.** A fase não está fechada no [TRACKRECORD](../TRACKRECORD.md): 10 de 11 tarefas ✅ (13.11 ⬜).
> O 13.7 virou ✅ em 2026-12-01 com o run 46595741008 no master, depois do #79: os 10 modelos da GhostCLI
> ficaram verdes, em 11 jobs, porque o glm-5.3-flash roda em 2 modos. Mas o aceite "noturno.yml rodou com provedor real ou terminou com aviso claro" segue desmarcado.
> Faltam **13.11** (migração `sqlx`/`rusqlite`), marcar esse aceite e a dupla auditoria.

**Data:** 2026-12-01 · **Base:** `master` em `82a7f56` (depois do #80) · **Plano:** [PLANO-100, F13](../PLANO-100.md)
· **Quadro:** [TASKS.md](../../TASKS.md) · **Memória:** [MEMORY.md](../../MEMORY.md)

## 1. Contexto Aprovado

Só o que o TRACKRECORD marca como ✅ (auditoria por build, testes e execução real):

- 13.1 job `test-windows`; 13.2 testes de Docker pulam com mensagem (`ZYLOS_EXIGIR_DOCKER=1` vira falha);
  13.3 job `test-docker` com prova de falha sem Docker; 13.4 `examples/` com 8 exemplos; 13.5 detector de
  simulação em Rust; 13.6 tabela de estado gerada de `docs/estado.toml`; 13.8 caos com `kill -9` em 5 pontos;
  13.9 `cargo deny` bloqueando. Auditoria registrada: CI run 251 do [#58](https://github.com/vmcosta01/zylos-next/pull/58)
  (`f573deb`) verde; merge em `1ac21d8`.
- 13.10 (regra "tudo em Rust"): crate `xtask` e `modelo_falso` em Rust,
  [#61](https://github.com/vmcosta01/zylos-next/pull/61); auditoria cruzada após o merge no #64.
- Aceites marcados: jobs verdes no master, Docker desligado faz o job falhar, 5 cenários de caos 10 vezes
  (todos pelo run 251 do #58).
- Não há relatório de fase em `evals/audits/` (a dupla auditoria do AGENTS.md não está registrada para o F13).

## 2. Artefatos Gerados

- `.github/workflows/ci.yml` (jobs `test-windows`, `test-docker`, `examples`, `caos`, `security-audit`)
- `crates/zylos-sandbox/src/testes.rs` (`exige_docker!`, `pode_usar_docker`)
- `examples/` (crate `zylos-exemplos`), `examples/tests/regras.rs`, `examples/tests/estado.rs`
- `scripts/simulados_permitidos.txt`, `docs/estado.toml`, `docs/estado.md`
- `apps/zylos-gateway/tests/caos.rs`
- `deny.toml` (3 exceções com motivo)
- `xtask/` (`migrar-skills`, `icones`, `wasm-peso`, `capturas`)
- `.github/workflows/noturno.yml` (13.7; ajustes em [#69](https://github.com/vmcosta01/zylos-next/pull/69),
  [#71](https://github.com/vmcosta01/zylos-next/pull/71), [#73](https://github.com/vmcosta01/zylos-next/pull/73),
  [#74](https://github.com/vmcosta01/zylos-next/pull/74), [#76](https://github.com/vmcosta01/zylos-next/pull/76),
  [#78](https://github.com/vmcosta01/zylos-next/pull/78), [#79](https://github.com/vmcosta01/zylos-next/pull/79))

## 3. Blockers Conhecidos

- **13.7:** roda no runner `zylos-noturno` no PC do Victor, só com a GhostCLI ([ADR-059](../../DECISIONS.md)).
  No run 46579959273 (#79) o glm-5.3 fechou os 9 exemplos e o glm-5.3-flash por texto falhou no 04 com
  argumentos embrulhados duas vezes; o #79 desembrulha. Depois disso, o run 46595741008 no master teve os
  10 modelos verdes (11 jobs) e fechou o 13.7.
- **13.7, contas diretas:** OpenAI e Anthropic sem crédito; segredos `ZYLOS_TESTE_*_KEY` são opcionais.
- **Desvio do plano (13.7):** os "40 testes ao vivo" não existiam; os exemplos fazem esse papel.
- **13.9/13.11:** exceção do SQLite embutido (RUSTSEC-2026-0459) no `deny.toml` até a migração.
- Anotado fora do F13 (log de 2026-11-29): 10 testes de `screen_share` falham no Windows por usarem
  `Command::new("echo")`.

## 4. Próximo Passo Esperado

1. Marcar no TRACKRECORD o aceite do noturno com o run 46595741008 (o 13.7 já está ✅).
2. 13.11: migrar `sqlx` 0.8 → 0.9 e `rusqlite` → 0.41+, tirar a exceção do `deny.toml`, `cargo deny` verde.
3. Atualizar o TRACKRECORD (linha de resumo e log).
4. **Dupla auditoria:** rodar a auditoria adversarial `f13-audit.md` e, depois das correções, a isolada
   `f13-audit-v2.md`. A fase só fecha com as duas **APPROVED** em `evals/audits/`, citadas neste handoff.

## 5. Perguntas Abertas

- O Victor quer voltar a ter OpenAI/Anthropic diretos no noturno? (decisão do Victor)
