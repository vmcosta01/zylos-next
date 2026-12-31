# HANDOFF F58 — Confiança verificável (anneal)

> **Situação em 2026-12-25:** 15 itens no registro: 12 concluídos ✅, 3 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F58 foi aprovada pela pessoa dona do sistema em 2026-12-12, com 15 itens, e traz para o zylos o modo de trabalho do anneal: quem acha a resposta não é confiável, quem confere é pequeno e mecânico; todo afrouxamento aparece no recibo; a pessoa dona do sistema revisa só uma superfície pequena e declarada.

O objetivo é tornar a confiança verificável, com higiene estática antes de executar código, contaminações gravadas no recibo, quarentena de subagentes, anéis de confiança entre crates, manifesto de arquivos críticos, mutação das guardas, revisão cega, bugs corrigidos em duas fases, anti-eco, auditoria do `unsafe`, severidade só pela evidência, piloto de verificação formal e red-team dos recibos, memória e skills.

O anneal é um verificador formal de Rust (MIR → Lean 4); usá-lo direto no zylos tem pouco valor hoje (isolamento só no Linux, alvo `x86_64-unknown-linux-gnu`, sem async/tokio/serde/FFI/SIMD), por isso fica como piloto P2 (58.14).

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 58.1 | Higiene estática antes de executar código de PR ou subagente: módulo único de auditoria de diff | ver log PR #279 |
| 58.2 | Contaminações no recibo: enum fechado `Contaminacao` gravado no recibo/ledger de cada execução | `zylos_agente::agui` (`selo_verde`, `selo`) e cockpit; testes `agui` e `selo_contaminado_fica_na_resposta_e_o_verde_nao` |
| 58.3 | Bloco "o que o Victor precisa olhar" no topo de cada PR aberto pelo zylos | `corpo_da_reversao` com `olhar::gerar`, `revisao::reabrir_por_superficie`; testes `reversao_traz_o_bloco_olhar`, `mexer_na_superficie_reabre_o_achado_resolvido`, `sem_saber_o_que_mudou_reabre_por_seguranca` |
| 58.4 | Quarentena de subagentes: cada subagente trabalha em clone separado e entrega um bundle | ver log PR #279 · aceite no PC 2026-12-23 (#508): testes `fora_do_escopo_e_recusado` e `auditoria_recusa_merge_e_historia_fora_da_base` |
| 58.5 | Limpeza de terminal/tela para todo texto vindo de modelo ou ferramenta | `GET /threads/:id/messages` passa por `tela::limpar`; teste `historico_sai_limpo_para_a_tela` |
| 58.6 | Anéis de confiança entre crates checados no CI | ver log PR #279 |
| 58.7 | Manifesto SHA-256 dos arquivos críticos | ver log PR #284 |
| 58.8 | Mutação das guardas no CI noturno, começando pelo classificador de risco | Em `guardas.toml`: 10 guardas novas de aprovação e sandbox, mutações rodadas uma a uma |
| 58.9 | Revisão cega e evidência com identidade completa (amplia F50) | ver log PR #287 · aceite no PC 2026-12-18 (#438): teste `zylos_prs` (filtro `achado_aberto`): achado aberto só fecha pelo revisor |
| 58.10 | Bug em duas fases: fase 0 trava que fecha a falha + teste ("Mitiga #N"); fase 1 correção de raiz | ver log PR #287 · aceite no PC 2026-12-18 (#438): testes da worktree: 7 testes de travas do xtask passam |
| 58.11 | Anti-eco quando bots escrevem specs, skills ou testes | Em `crates/zylos-prs/src/eco.rs`: `eco::fontes` e `eco::polaridade` |
| 58.12 | Auditoria do unsafe: `#![forbid(unsafe_code)]` nos crates que não usam | Em `.github/workflows/noturno.yml`: job "Miri no RAG" com 22 testes do zylos-rag |
| 58.13 | Severidade só pela evidência (amplia 50.1) | ver log PR #287 |
| 58.14 | Piloto de verificação formal com o anneal | job noturno "Prova formal (anneal)" verde no master (run de 2026-12-14 23:51 UTC, commit b97cab05) |
| 58.15 | Red-team dos próprios recibos, memória e skills | ver log 2026-12-13 (PR #292) |

## 3. Blockers Conhecidos

- 58.1 (🟡): código pronto, falta prova em uso real; evidência é apenas "ver log PR #279".
- 58.8 (🟡): código pronto, falta prova em uso real; aceite esperado: noturno de mutação verde.
- 58.12 (🟡): código pronto, falta prova em uso real; aceite esperado: noturno do Miri verde.

## 4. Próximo Passo Esperado

1. Confirmar a prova em uso real do item 58.1, hoje apenas com referência ao log do PR #279.
2. Rodar o noturno de mutação e confirmar que fica verde, conforme o aceite do item 58.8.
3. Rodar o noturno do Miri e confirmar que fica verde, conforme o aceite do item 58.12.

## 5. Perguntas Abertas

Nenhuma no registro.
