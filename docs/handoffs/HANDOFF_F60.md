# HANDOFF F60 — Especificar antes de programar

> **Situação em 2026-12-25:** 14 itens no registro: 12 concluídos ✅, 2 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

- A fase F60 foi aprovada pela pessoa dona do sistema em 2026-12-15, com 14 itens, e o plano está em `docs/PLANO-100.md`, seção F60.
- O objetivo é levar ao zylos o ciclo do spec-kit: regras do projeto, especificar, esclarecer, planejar, tarefas, conferir e implementar, com cuidado especial para os arquivos que o zylos grava em projetos alheios.
- A base é o `zylos-cli spec` da fase 56.7 (PR #290): proposta, aprovação, código e conferência por teste. A análise de referência está em `docs/reverse-engineering/spec-kit-2026-12-14.md`.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 60.1 | Plano e tarefas a partir da spec, e retomada. | `crates/zylos-agente/src/tarefas_spec.rs`, `zylos-cli spec tarefas`; `apps/zylos-cli/tests/spec_tarefas.rs` |
| 60.2 | Perguntar antes de adivinhar, com limite. | `crates/zylos-agente/src/esclarecer.rs`, `zylos-cli spec esclarecer`; `apps/zylos-cli/tests/spec_esclarecer.rs` |
| 60.3 | Conferência de consistência entre spec, plano e tarefas. | `crates/zylos-agente/src/analise_spec.rs`, `zylos-cli spec analisar` |
| 60.4 | Checklist do texto do requisito. | `crates/zylos-agente/src/checklist_requisito.rs`, `zylos-cli spec checklist`; `spec_ciclo.rs` |
| 60.5 | Arquivos com dono. | `crates/zylos-pensar/src/donos.rs` (manifesto `.zylos/arquivos.json`) |
| 60.6 | Levar o zylos para outros agentes de código. | `zylos-cli exportar --para claude-code\|codex\|copilot\|gemini`; `apps/zylos-cli/tests/exportar.rs` |
| 60.7 | Regras do projeto com versão. | `crates/zylos-agente/src/regras_versao.rs`; `zylos-cli instrucoes revisar [--gravar]` |
| 60.8 | Prompts e skills em camadas. | `crates/zylos-agente/src/camadas.rs`; `zylos-cli instrucoes pilha` |
| 60.9 | Catálogo comunitário só para descobrir. | `crates/zylos-mods/src/fontes.rs`; `mods instalar` |
| 60.10 | Instalar skill com volta atrás. | `skills.publicar` (`crates/zylos-skills`) |
| 60.11 | Fluxos: chamar outro fluxo, encaixes e condição bem explicada. | `crates/zylos-fluxos/src/lib.rs`; `/fluxos/validar` |
| 60.12 | Erros iguais em todo lugar. | `crates/zylos-contrato/src/erros.rs` |
| 60.13 | Arquivo de configuração vale inteiro ou não vale. | `crates/zylos-pensar/src/config_inteira.rs` |
| 60.14 | Nada trava sem tela. | `apps/zylos-cli/src/pergunta.rs` (`pergunta::confirmar`, `ZYLOS_SEM_TELA=1`); `apps/zylos-cli/tests/sem_tela.rs` |

## 3. Blockers Conhecidos

- 60.5 (🟡): código pronto, falta prova em uso real; aceite esperado: ganchos (51.4) e mods (46.10) usando os arquivos com dono.
- 60.10 (🟡): código pronto, falta prova em uso real; aceite esperado: o mesmo mecanismo na instalação de skills por catálogo (51.4).
- 60.14: aceite esperado: `spec esclarecer` usando `pergunta::ha_tela`.

## 4. Próximo Passo Esperado

1. Confirmar, em uso real, que os ganchos (51.4) e os mods (46.10) usam os arquivos com dono da 60.5.
2. Confirmar, em uso real, que a instalação de skills por catálogo (51.4) usa o mesmo mecanismo de volta atrás da 60.10.
3. Confirmar que o `spec esclarecer` usa `pergunta::ha_tela` no modo sem tela da 60.14.

## 5. Perguntas Abertas

Nenhuma no registro.
