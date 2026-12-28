# HANDOFF F44 — Contexto pesquisável, escrita de skills e portão anti-sorte

> **Situação em 2026-12-25:** 12 itens no registro: 8 concluídos ✅, 4 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F44 foi aprovada pela pessoa dona do sistema em 2026-12-09, com 12 itens. O objetivo é tornar o contexto pesquisável, melhorar a escrita de skills e aplicar um portão anti-sorte nos laços de melhoria.

O zylos já guarda saídas grandes fora da conversa, mas só as reencontra pela chave do depósito e as perde em 30 minutos. A fase busca busca ranqueada em tudo o que saiu na sessão, trecho literal escolhido pelo pedido e retomada determinística depois da compactação.

As skills hook-master e follow-up-master trazem regras de escrita; o guia Team Folder, o resumo em três listas; o checklist dos 7 testes de trading, as travas contra aceitar melhora por sorte. A análise de referência está em `docs/reverse-engineering/context-mode-skills-guias-2026-12-09.md`.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 44.1 | `contexto.buscar` 🟡; rodada real: meta de−30% de tokens não atingida | PR #281 |
| 44.2 | Trechos pela intenção em `codigo.executar`/`_wsl` e `arquivos.ler`; testes de trechos (7) | PR #281 |
| 44.3 | Fatiamento por estrutura implementado | PR #288 |
| 44.4 | Resumo de forma para JSON e log grandes implementado | PR #288 |
| 44.5 | Estado compacto de 2 KB, ligado por padrão, `ZYLOS_ESTADO_COMPACTO=0` desliga; testes do bloco (mesmo histórico = mesmo bloco, 300 edições, ponteiro) | PR #334 |
| 44.6 | Lembrança empurrada, desligada por padrão, com `ZYLOS_LEMBRANCA=1`; teste do laço `estado_lembranca.rs` | PR #334 |
| 44.7 | Economia por ferramenta/subagente, rota `/economia`, `doutor --economia` | PR #281 |
| 44.8 | Aposta perdida implementada | PR #288 |
| 44.9 | Lint de escrita de skills no `zylos-skills` implementado | PR #288 |
| 44.10 | Formato fixo do conselho da 34.11 implementado | PR #288 |
| 44.11 | Resumo "o que precisa de mim" em três listas implementado | PR #288 |
| 44.12 | Portão anti-sorte nos laços de melhoria implementado | PR #288 |

## 3. Blockers Conhecidos

- 44.1: falta prova em uso real; a meta de −30% de tokens não foi atingida na rodada real.
- 44.5: falta aceite — régua 57.7 no PC com a chave e "não relê arquivos editados em ≥ 8 de 10".
- 44.6: falta aceite — régua 57.7 no PC e pergunta sobre erro de antes da compactação recebe a linha certa sem ferramenta.
- 44.12: falta prova em uso real.

## 4. Próximo Passo Esperado

1. Rodar a régua 57.7 no PC com a chave para 44.5 e 44.6.
2. Verificar em 44.5 se a tarefa continua sem reler arquivos já editados em ≥ 8 de 10 execuções.
3. Verificar em 44.6 se uma pergunta sobre erro de antes da compactação recebe a linha certa sem chamada de ferramenta.
4. Repetir a rodada real de 44.1 e 44.12 para comprovar o uso em produção.

## 5. Perguntas Abertas

Nenhuma no registro.
