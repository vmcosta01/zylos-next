# HANDOFF F38 — Lições da rodada de repositórios de 2026-12-03

> **Situação em 2026-12-25:** 10 itens no registro: 7 concluídos ✅, 3 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F38 foi aprovada pelo Victor em 2026-12-03, no registro #139, incluindo a dependência nova tree-sitter do item 38.5. O objetivo é trazer para o zylos o que graphify, codegraph, CodeWiki, ponytail, superpowers, mattpocock/skills, affectUI e a atualização do ruflo fazem melhor, conforme a comparação em `docs/reverse-engineering/rodada-2026-12-03.md`.

A ordem de trabalho prevista é 38.1 → 38.2 → 38.3 → 38.4 → 38.5 → 38.6 → 38.7 → 38.8, com o 38.2 começando pela confirmação de se `RelayStore::authenticate` está ligado às rotas. As regras 38.9 e 38.10 entram quando os itens 37.8 e 37.4 forem feitos. Antes de implementar cada item, reconfere no relatório de origem a linha citada.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 38.1 | Teste que confere se todo tipo citado no `ARCHITECTURE.md` existe no código, com teste de mutação e segundo teste sobre a lista de nomes de fora, que confere que ela continua atual. | `xtask/tests/doc_arquitetura.rs` |
| 38.2 | Pareamento do celular: token conferido em toda rota do relay, validade do aparelho, teto de aparelhos e queda das conexões abertas ao revogar. | Log de 2026-12-05 (F38 celular) |
| 38.3 | Celular só lê por padrão: papel por aparelho, padrão "Leitor". | Log de 2026-12-05 (F38 celular) |
| 38.4 | O que sai para o celular é lista fechada de campos (`VisaoRemota`). | Log de 2026-12-05 (F38 celular) |
| 38.5 | Mapa de código com ligações (quem chama quem, com arquivo, linha, trecho e confiança) por árvore sintática (tree-sitter), para Rust, Python, TypeScript/TSX, JavaScript e Go. | Crate `zylos-grafo-codigo` |
| 38.6 | Raio de impacto antes de editar, sobre o 38.5: `raio_por_simbolos`, `raio_por_linhas` e `linhas_do_diff`. | `raio_por_simbolos`, `raio_por_linhas`, `linhas_do_diff` |
| 38.7 | Ideia vetada não volta: consulta a `EstadoProposta::Rejeitada` e recusas da conversa antes de propor, com deduplicação por semelhança. Ideia recusada não volta, mesmo com outras palavras. Pedido de pessoa nunca é barrado. | `zylos-evolucao/src/vetos.rs`, `Evolucao::vetar_ideia`, `vetos`, `retirar_veto` |
| 38.8 | Cache de respostas em pedidos determinísticos repetidos (`CachePedidos`) e `CerebroComCache` (opcional). Só guarda resposta final sem chamada de ferramenta. | `CachePedidos`, `CerebroComCache` |
| 38.9 | Regra no 37.8: entrega declarada no início; a tarefa só termina quando ela existe. | `crates/zylos-agente/src/entrega.rs` |
| 38.10 | Regra no 37.4: acima de um tamanho, tarefa grande começa no modo plano (ligado de fábrica nos bots que programam; ajuste na tela Preferências ou `ZYLOS_RESUMO_ANTES`), resumo simples aprovado pelo Victor antes de qualquer código. | `crates/zylos-agente/src/porte.rs` |

## 3. Blockers Conhecidos

- 38.2: 🟡 código pronto, falta prova em uso real. A evidência registrada é o log de 2026-12-05 (F38 celular).
- 38.3: 🟡 código pronto, falta prova em uso real. A evidência registrada é o log de 2026-12-05 (F38 celular).
- 38.4: 🟡 código pronto, falta prova em uso real. A evidência registrada é o log de 2026-12-05 (F38 celular).
- 38.9: ✅ concluído com prova. Aceite no PC em 2026-12-23 (#508): a tarefa só terminou com a entrega declarada pronta.
- 38.10: ✅ concluído com prova. Aceite no PC em 2026-12-23 (#508): tarefa grande pediu a aprovação do resumo antes de começar.

## 4. Próximo Passo Esperado

1. Confirmar a prova em uso real dos itens 38.2, 38.3 e 38.4, a partir do log de 2026-12-05 (F38 celular).
2. Manter os itens 38.1, 38.5, 38.6, 38.7, 38.8, 38.9 e 38.10 como concluídos com prova, sem nova alteração, salvo se surgir regressão.

## 5. Perguntas Abertas

Nenhuma no registro.
