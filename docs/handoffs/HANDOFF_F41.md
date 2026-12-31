# HANDOFF F41 — Mods do zylos

> **Situação em 2026-12-25:** 15 itens no registro: 9 concluídos ✅, 6 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F41 foi aprovada pela pessoa dona do sistema em 2026-12-06, com 15 itens, e a seção foi criada na passada única de 2026-12-08, com rascunho e conferência por modelos diferentes via GhostCLI.

O objetivo é ter o que os mods do Claude fazem — painéis fixos, faixa acima do chat, linha de status, avisos, temas, comandos com barra sem modelo, ganchos em cada ação, estilos de resposta, catálogo, criar mod pedindo no chat — e ser melhor que eles em segurança: no Claude o mod roda sem caixa de areia e com todos os privilégios da pessoa; no zylos todo mod roda em wasm isolado no gateway/daemon, só com as permissões declaradas e aprovadas, assinado e desligável na hora.

A tela recebe descrições declarativas (texto, lista, tabela, barra, gráfico, botões) desenhadas por componentes do cockpit, nunca HTML do mod. A base existente citada no plano inclui `zylos-ganchos`, `zylos-sandbox/src/plugin_skill.rs`, `skin_themes.rs`, `barra_status.rs`, `toast_container.rs`, `command_palette.rs`, `comandos_contexto.rs`, `ganchos_painel.rs` e `extra_host.rs`. A análise de referência está em `docs/reverse-engineering/mods-claude-2026-12-06.md`.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 41.1 | Pacote `mod.toml` com assinatura, com 44 testes e aceite no PC em 2026-12-18 (#438) com 53 testes de `zylos-mods` ok | `cargo test -p zylos-mods` |
| 41.2 | Caixa de areia wasm no gateway, com 16 testes e aceite no PC em 2026-12-18 (#438) com 16 testes da caixa wasm ok | `tests/caixa.rs` |
| 41.3 | Ganchos wasm com eventos, com 23 testes de ganchos e 14 do agente, e aceite no PC em 2026-12-18 (#438) com 14 testes de ganchos do agente ok | `tests/ganchos.rs` |
| 41.4 | Modo seguro, recarregar e validar, com `tests/gerente.rs` (9 testes) e 4 da CLI, e aceite no PC em 2026-12-18 (#438) com 9 testes do gerente ok | `tests/gerente.rs` |
| 41.5 | Telas declarativas no cockpit, código pronto, falta prova em uso real | — |
| 41.6 | Linha de status pelos mods, com `tests/acoes.rs` (`status_do_mod`) e aceite no PC em 2026-12-18 (#438) com `status_do_mod` ok | `tests/acoes.rs` |
| 41.7 | Comandos sem modelo, na paleta, com `tests/acoes.rs` e teste manual na CLI, e aceite no PC em 2026-12-18 (#438) com `roda_comando_com_e_sem_prefixo` ok | `tests/acoes.rs` |
| 41.8 | Ferramentas de mods com limites, com `tests/acoes.rs` (`lista_e_roda_ferramenta`) e aceite no PC em 2026-12-18 (#438) com `lista_e_roda_ferramenta` ok | `tests/acoes.rs` |
| 41.9 | Escopos do usuário e do projeto, código pronto, falta prova em uso real; mods do projeto vencem os do usuário | — |
| 41.10 | Recursos nativos desligáveis, com `tests/acoes.rs` (`nativos_desligaveis`) e aceite no PC em 2026-12-18 (#438) com `nativos_desligaveis` ok | `tests/acoes.rs` |
| 41.11 | Criar mod pedindo no chat, código pronto, falta prova em uso real | — |
| 41.12 | Temas instaláveis, com aceite no PC em 2026-12-24 (#531): tema de mod assinado muda as cores, continua ao recarregar e volta ao padrão; 3 valores inválidos recusados | — |
| 41.13 | Estilos de resposta com custo, código pronto, falta prova em uso real | — |
| 41.14 | Catálogo de mods assinado, código pronto, falta prova em uso real | — |
| 41.15 | Mods sem tela na CLI e no Telegram, código pronto, falta prova em uso real | — |

## 3. Blockers Conhecidos

- 41.1, 41.2, 41.3, 41.4, 41.6, 41.7, 41.8 e 41.10: concluídos com prova, aguardando auditoria.
- 41.5: código pronto, falta prova em uso real; sem evidência registrada.
- 41.9: código pronto, falta prova em uso real; sem evidência registrada.
- 41.11: código pronto, falta prova em uso real; sem evidência registrada.
- 41.12: concluído com prova no aceite de 2026-12-24 (#531); sem auditoria registrada.
- 41.13: código pronto, falta prova em uso real; sem evidência registrada.
- 41.14: código pronto, falta prova em uso real; sem evidência registrada.
- 41.15: código pronto, falta prova em uso real; sem evidência registrada.

## 4. Próximo Passo Esperado

1. Auditar os itens 41.1, 41.2, 41.3, 41.4, 41.6, 41.7, 41.8 e 41.10, que estão aguardando auditoria.
2. Provar em uso real o item 41.5, telas declarativas no cockpit, e registrar a evidência.
3. Provar em uso real o item 41.9, escopos do usuário e do projeto, e registrar a evidência.
4. Provar em uso real o item 41.11, criar mod pedindo no chat, e registrar a evidência.
5. Provar em uso real o item 41.13, estilos de resposta com custo, e registrar a evidência.
6. Provar em uso real o item 41.14, catálogo de mods assinado, e registrar a evidência.
7. Provar em uso real o item 41.15, mods sem tela na CLI e no Telegram, e registrar a evidência.

## 5. Perguntas Abertas

Nenhuma no registro.
