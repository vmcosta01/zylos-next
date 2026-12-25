# HANDOFF F45 — Ideias do icm-architect: etapas com contrato e checagem que para o fluxo

> **Situação em 2026-12-25:** 14 itens no registro: 12 concluídos ✅, 2 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F45 foi aprovada pelo Victor em 2026-12-09, com 14 itens, e o plano é a seção F45 do PLANO-100, item #227. O objetivo é adaptar ao zylos as ideias do método ICM (RinDig/icm-architect, MIT, Jake Van Clief; Van Clief & McDermott, arXiv:2603.16021), em que a estrutura de pastas orquestra o agente: cada etapa tem um contrato curto (o que lê, faz, escreve e como é conferida), termina numa checagem `pass`/`fail` que para o fluxo e carrega no máximo cerca de 8 mil tokens.

O zylos já lia `AGENTS.md` (`zylos-agente/src/instrucoes.rs`), já tinha fluxos (`zylos-fluxos`) e impacto de mudança em código (`zylos-grafo-codigo/src/impacto.rs`); a fase cobre o restante. Só ideias foram adotadas: nenhum código Python é copiado. Não se copia `viz.py` (bibliotecas por CDN) nem o texto da skill como está. A análise está em `docs/reverse-engineering/icm-architect-2026-12-09.md`.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 45.1 | Contrato de etapa `CONTEXT.md` com parser e montador; 13 testes; aceite no PC em 2026-12-23 (#508): etapas receberam só as entradas declaradas. | `crates/zylos-agente/src/contrato.rs` |
| 45.2 | Exclusões do contrato aplicadas pelo carregador, não só pedidas ao modelo; arquivo excluído não roda nem entra nas mensagens; busca e listagem filtradas; aceite no PC em 2026-12-23 (#508): arquivo excluído pelo contrato foi barrado. | `crates/zylos-agente/src/ganchos.rs` (`nao_carregar`) e `crates/zylos-agente/tests/nao_carregar.rs` |
| 45.3 | Bloco "portão" em `zylos-fluxos`: a etapa grava `check.md` com primeira linha `pass` ou `fail: motivo`; recusa checagem velha; aceite no PC em 2026-12-23 (#508): portão com `pass` seguiu; com `fail`, parou a etapa seguinte e mostrou o motivo. | `crates/zylos-fluxos/src/portao.rs` e `apps/zylos-gateway/src/orchestrate_api.rs` |
| 45.4 | Saída de cada etapa gravada como arquivo editável em `output/`; regravada só se ainda é a do zylos (sha256 em `.zylos/saidas.sha256`); aceite no PC em 2026-12-23 (#508): edição da pessoa na saída da etapa foi mantida. | `apps/zylos-gateway/src/orchestrate_api.rs` |
| 45.5 | Verificador de links e entradas em markdown; `zylos-cli documentos links` confere links, notas-esboço e entradas de `CONTEXT.md`; aceite no PC em 2026-12-23 (#508): 2.566 links conferidos no repositório real, sem falso alarme; na cópia incompleta, acusou os 99 ausentes. | `crates/zylos-documentos/src/links.rs` |
| 45.6 | Verificador de citações literais contra a fonte guardada, palavra por palavra; marca `CitacaoNaoLiteral` no recibo; 5 testes + recibos; aceite no PC em 2026-12-23 (#508): citação literal de modelo real conferida palavra por palavra; a inventada foi marcada com respostas roteirizadas. | `crates/zylos-agente/src/citacao_literal.rs` |
| 45.7 | Lista de termos proibidos (keep-out) conferida em toda saída e no CI; `zylos-cli documentos proibidos` e passo no CI com `.github/proibidos.sha256`. | `crates/zylos-documentos/src/proibidos.rs` |
| 45.8 | Teto de contexto por etapa declarado no contrato (~8 mil tokens), com `ao_estourar = avisar/bloquear`; aceite no PC em 2026-12-23 (#508): etapa acima do teto barrada. | `crates/zylos-agente/src/contrato.rs` |
| 45.9 | `_index.md` por pasta gerado do frontmatter, nunca editado à mão; `zylos-cli documentos indice [--conferir]`; 2 testes; aceite no PC em 2026-12-23 (#508): 36 índices, só o mudado acusado. | `crates/zylos-documentos/src/indice_pasta.rs` |
| 45.10 | Impacto de mudança em documentos e processos (`consumes`/`produces`) e registro de consumidores de fora; `zylos-cli documentos impacto`; 3 testes; aceite no PC em 2026-12-23 (#508): impacto direto e indireto certos. | `crates/zylos-grafo-codigo/src/impacto_docs.rs` |
| 45.11 | Reorganizar pastas com segurança: inventário, proposta aprovada, cópia, conferência de contagem e hash, só então apagar; `documentos reorganizar propor/aplicar --aprovado`; 5 testes; aceite no PC em 2026-12-23 (#508): reteste depois do #502, links, entradas de contrato e `consumes` reescritos. | `crates/zylos-documentos/src/reorganizar.rs` |
| 45.12 | Teste do "agente frio": orientar-se e saber o status só lendo os arquivos; `documentos frio`; 2 testes; aceite no PC em 2026-12-23 (#508): problemas apontados conferem com a pasta. | `crates/zylos-documentos/src/agente_frio.rs` |
| 45.13 | Uma casa por fato: aponta o mesmo fato copiado em dois documentos e sugere link; `documentos fatos`; 2 testes; aceite no PC em 2026-12-23 (#508): 530 fatos repetidos apontados; depois de corrigir um, o aviso caiu para 529. | `crates/zylos-documentos/src/fatos.rs` |
| 45.14 | Projeto começa com questionário fixo (voz, regras, o que é "pronto") respondido uma vez, e regra contra estrutura em excesso; `Loja::questionario` e `excesso()`; 2 testes. | `crates/zylos-empresa/src/questionario.rs` |

## 3. Blockers Conhecidos

- 45.7 (🟡): código pronto, falta prova em uso real. Falta conferir também a saída das etapas de agente no gateway.
- 45.14 (🟡): código pronto, falta prova em uso real. Falta ligar o questionário à criação de projeto (F31).
- Os demais 12 itens estão ✅, concluídos com prova de aceite no PC em 2026-12-23 (#508).

## 4. Próximo Passo Esperado

1. Conferir a lista de termos proibidos (45.7) também na saída das etapas de agente no gateway, para fechar o aceite do item.
2. Ligar o questionário (45.14) à criação de projeto (F31), para fechar o aceite do item.
3. Com 45.7 e 45.14 provados em uso real, marcar os dois como ✅ e encerrar a fase F45.

## 5. Perguntas Abertas

Nenhuma no registro.
