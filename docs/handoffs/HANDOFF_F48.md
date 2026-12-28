# HANDOFF F48 — Ideias do CodeRabbit para a revisão de PRs

> **Status:** 6 de 6 tarefas ✅. 48.1 a 48.5 no [#300](https://github.com/vmcosta01/zylos-next/pull/300) e 48.6 no
> [#417](https://github.com/vmcosta01/zylos-next/pull/417), com aceite no PC no [#539](https://github.com/vmcosta01/zylos-next/pull/539).

**Data:** 2026-12-25 · **Plano:** [PLANO-100, F48](../PLANO-100.md) · **Registro:** [TRACKRECORD.md](../TRACKRECORD.md) · **Auditoria:** [f48-audit.md](../../evals/audits/f48-audit.md)

## 1. O que ficou pronto

Tudo em `crates/zylos-prs/src/`, chamado pela fila (`ciclo.rs`) e pela linha de comando (`apps/zylos-cli/src/prs.rs`):

- **48.1 `instrucoes.rs`:** regras de revisão por pasta em `.zylos/revisao.toml`, mais `AGENTS.md` e `CLAUDE.md`, lidas no commit da base.
- **48.2 `licoes.rs` e `triagem_autor.rs`:** achado rejeitado não volta; `zylos prs licoes-semana` abre um PR com as regras novas.
- **48.3 `portao.rs`:** saída NDJSON e código 2 quando há achado da gravidade pedida ou acima.
- **48.4 `sintaxe.rs`:** regras de sintaxe em `.zylos/regras-sintaxe.toml`, com a linha do achado.
- **48.5 `triagem.rs`:** PRs abertos pela necessidade de cada um, com um resumo por dia.
- **48.6 `jornada.rs`:** `zylos prs jornada <n>` repete na sandbox os passos do corpo do PR e comenta a prova.

## 2. O que saber antes de mexer

- A jornada roda código do PR: PR de fork é recusado e a pasta passa pela guarda de armadilhas antes do primeiro passo.
- O bloco da jornada precisa abrir e fechar; sem o fim é erro, para as listas do resto do corpo não virarem comandos.
- A triagem não decide nada: quem libera um PR é a fila.

## 3. Pendências

Nenhuma da fase.
