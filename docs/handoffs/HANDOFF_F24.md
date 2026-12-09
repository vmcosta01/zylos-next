# HANDOFF F24 — Destino dos crates órfãos

> **Status:** 5 de 6 tarefas ✅ no [#86](https://github.com/vmcosta01/zylos-next/pull/86) (mesclado). O aceite
> final espera os 4 crates reservados serem ligados nas tarefas donas.

**Data:** 2026-12-03 · **Plano:** [PLANO-100, F24](../PLANO-100.md) · **Registro:** [TRACKRECORD.md](../TRACKRECORD.md)

## 1. Contexto Aprovado

- **24.1:** `cargo metadata` no master `6acc349` achou 20 crates sem nenhum pacote dependendo deles.
- **24.2a:** egress, vault e audit-log já estavam ligados; independent-verifier é o binário `zylos-verificar`;
  router, panel, hermes-adapter e mobile ficam reservados com tarefa dona.
- **24.2b:** nada a fundir de fato; as funções já tinham sido refeitas em outros crates ou foram arquivadas com
  destino documentado.
- **24.2c:** 16 crates movidos para `arquivo/crates/` fora do workspace (`exclude = ["arquivo"]`); 7 módulos
  simulados removidos; 10 linhas saíram de `scripts/simulados_permitidos.txt`.
- **24.3:** teste de arquitetura (`examples/tests/arquitetura.rs`) garante que nenhum crate do workspace fica sem dono.
- **24.4:** ARCHITECTURE.md e PROJECT_STRUCTURE.md com a lista nova de arquivados e reservados.

## 2. Artefatos Gerados

`arquivo/crates/` (16 crates), `arquivo/modulos/` (7 módulos), `arquivo/README.md` (onde cada função vive hoje),
`examples/tests/arquitetura.rs`. Cerca de 22.400 linhas de Rust saíram da compilação, do clippy e da revisão.

## 3. Pendências

- Ligar os 4 reservados: router (25.1k), panel (25.1e), hermes-adapter (27.7) e mobile (F29 / 25.3).
- Auditoria de 2026-12-03 (Fable 5.2 pela GhostCLI, código escrito e conferido pelo mesmo modelo): sem defeito
  real; o CI do #86 compilou o workspace inteiro depois das remoções.

## 4. Como continuar

1. Fazer 25.1k, 25.1e, 27.7 e F29; cada uma liga o seu crate reservado.
2. Rodar `cargo test -p zylos-exemplos --test arquitetura` depois de cada ligação.
3. Com os 4 ligados, marcar o aceite da F24 no [TRACKRECORD](../TRACKRECORD.md).
