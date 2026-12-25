# HANDOFF F62 — Aprender com o GPUI do Zed (testes, CI e travamentos)

> **Situação em 2026-12-25:** 13 itens no registro: 8 concluídos ✅, 5 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase foi aprovada pelo Victor em 2026-12-15, com13 itens. O objetivo é trazer do código do zed-industries/gpui (@ae35287, Apache-2.0) os métodos de teste, CI e medição que fazem um projeto grande em Rust andar sem quebrar. A tela **não** é trocada: o Leptos e o Tauri continuam, porque a versão web do GPUI desenha num canvas sem leitor de tela, não abre a janela de escolher arquivo, não entrega arquivo arrastado, não tem plataforma Android e ainda está antes da 1.0. A reavaliação só deve acontecer se o GPUI ganhar 1.0, Android e leitor de tela na web.

O zylos já tinha mola de animação com troca de alvo e "reduzir movimento", teclado WAI-ARIA em listas e abas, aviso único por execução travada e licenças no `deny.toml`; a fase cobre o que faltava. A ordem prevista era 62.3, 62.2, depois 62.1 e 62.4 juntos (mesmo relógio controlado), e o resto junto com os itens que complementa (62.8 com 59.2, 62.9 com 59.3).

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 62.1 | 🟡 Relógio de teste controlado e número-semente (`RelogioFalso`, `semente::para_cada`) | `crates/zylos-relogio` |
| 62.2 | 🟡 CI que roda só o que mudou, com jobs `mudancas` e `ci-ok` | `.github/workflows/ci.yml` |
| 62.3 | 🟡 Cache gravado só no `master`, ações fixadas por SHA, `persist-credentials: false`, job `fluxos` | `.github/workflows/*.yml` |
| 62.4 | 🟡 Vigia de travamento do gateway e do daemon, com campo `vigia` em `/health/detalhada` | `zylos_relogio::vigia` |
| 62.5 | ✅ Atalhos por contexto no cockpit, com precedência do mais fundo e atalhos da pessoa no `localStorage` por cima dos de fábrica | `apps/zylos-cockpit/src/atalhos.rs` |
| 62.6 | ✅ Lista virtualizada que só desenha a janela visível com folga, com âncora no topo e segue o fim só para quem está no fim | `apps/zylos-cockpit/src/lista_virtual.rs` |
| 62.7 | ✅ Uma busca por vez para o mesmo pedido, com `EmVoo` ligado em `web.ler`, `documentos.importar` e `modelos_api.rs` | `crates/zylos-ferramentas/src/em_voo.rs`, `apps/zylos-gateway/src/modelos_api.rs` |
| 62.8 | ✅ Contadores de instruções, trocas de contexto e alocações, com comparador antes/depois e piso de ruído de 10% | `xtask/src/orcamento.rs` |
| 62.9 | 🟡 Fotos de tela com procedência (`procedencia.json` com commit, imagem do runner, Chrome e sistema), com `--aprovar`/`--do-log` exigindo `--execucao N` | `xtask/src/capturas/procedencia.rs` |
| 62.10 | ✅ Ouvintes que podem se descadastrar no meio do disparo sem pular ninguém nem disparar duas vezes | `crates/zylos-live-comm/src/event_bus.rs` |
| 62.11 | ✅ Exemplos dos guias viram testes executados no CI, com blocos `toml bot` e `toml provedores` passando pelos carregadores de verdade | `examples/tests/guias.rs` |
| 62.12 | ✅ Detector de vazamento nos testes do gateway e do daemon, com `presas()` acusando execução terminada ainda segura | `apps/zylos-gateway/src/execucoes_api.rs` |
| 62.13 | ✅ Guarda contra dublê de teste em produção, com `cargo deny check bans` reprovando ao pôr o dublê no daemon | `deny.toml`, `xtask/src/dubles.rs` |

## 3. Blockers Conhecidos

- 62.1 🟡: falta estender `para_cada` aos testes de retomada, daemon e execuções.
- 62.2 🟡: falta prova em uso real de que um PR só de documentação passa em poucos minutos com "CI concluído" verde.
- 62.3 🟡: falta prova em uso real de que o job "Workflows (actionlint e zizmor)" fica verde no CI.
- 62.4 🟡: falta prova em uso real do campo `vigia` no PC depois de suspender e acordar o Windows, sem travamento falso.
- 62.9 🟡: falta a primeira promoção real das fotos-base a partir de uma execução do CI; as 94 fotos aprovadas já trazem `procedencia.json`.

## 4. Próximo Passo Esperado

1. Estender `para_cada` aos testes de retomada, daemon e execuções (62.1).
2. Abrir um PR só de documentação e confirmar que passa em poucos minutos com "CI concluído" verde (62.2).
3. Confirmar o job "Workflows (actionlint e zizmor)" verde no CI (62.3).
4. Suspender e acordar o Windows e conferir o campo `vigia` em `/health/detalhada`, sem travamento falso (62.4).
5. Fazer a primeira promoção real das fotos-base a partir de uma execução do CI (62.9).

## 5. Perguntas Abertas

Nenhuma no registro.
