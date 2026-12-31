# HANDOFF F47 — Ideias dos guias Altari: tarefa explicada vira skill, mapa do que automatizar e lote paralelo sem conflito

> **Situação em 2026-12-25:** 11 itens no registro: 1 concluídos ✅, 10 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase foi aprovada pela pessoa dona do sistema em 2026-12-10, com 4 itens iniciais e os itens 47.5 a 47.11 acrescentados no mesmo dia, no PR #237.
O objetivo é transformar o trabalho de uma pessoa em arquivos que agentes executam e rodar vários agentes em paralelo com segurança, a partir de quatro guias da Altari: Fable Mode, Encode Your Business, Build the Company Brain First e The Agentic Backend.
Quase tudo já estava no plano (42.1/42.2, 37.2/37.8/37.13/37.23, 45.1, 45.14, 32.10/37.15, 14.2/37.3); a fase ficou com os itens que faltavam, e nenhum texto dos guias foi copiado.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 47.1 | Entrevista de tarefa vira skill: 8 perguntas geram 7 seções que passam no lint da 44.9; a ferramenta grava só rascunho e publicar pede aprovação; o coordenador conduz a entrevista. | `crates/zylos-skills/src/entrevista.rs`; `crates/zylos-ferramentas/src/skills.rs`; `apps/zylos-cli/src/entrevistar.rs`; `crates/zylos-empresa/src/projeto.rs` |
| 47.2 | Mapa do que automatizar: rubrica de 4 perguntas (0-2 cada), ganho = nota/8 × minutos, erro caro nunca no topo sem aviso e próxima skill via `zylos-cli entrevistar`; tela no cockpit. | `crates/zylos-skills/src/automatizar.rs`; `apps/zylos-cockpit/src/components/meu_mes.rs` |
| 47.3 | Divisor de lote sem conflito: previsão por arquivos/símbolos citados e raio de impacto, ondas por pacote; medido em 10 PRs antigos, 0 pares em paralelo com arquivo em comum no modo por pacote (4 no modo por arquivo). Ligado ao coordenador. | `crates/zylos-grafo-codigo/src/lote.rs`; `apps/zylos-gateway/src/coordenador.rs` |
| 47.4 | Carta de despedida do modelo: pedido e leitura validada da carta, 10-16 skills, linha final única; ferramenta grava só rascunhos e índice por ganho; disparo na troca do modelo padrão. | `crates/zylos-skills/src/despedida.rs`; `crates/zylos-ferramentas/src/skills.rs`; `apps/zylos-gateway/src/atalhos_pr.rs`; `apps/zylos-gateway/src/bots_api.rs`; `apps/zylos-cockpit/src/components/configuracao.rs` |
| 47.5 | Ler mais formatos em Rust: CSV/TSV, XLSX e PPTX lidos do ZIP/XML sem dependência nova; PDF sem texto vai ao OCR (`pdftoppm` + `tesseract`) e sai marcado `[texto via OCR]`. | `crates/zylos-rag/src/formatos.rs` |
| 47.6 | MCP: skills de um servidor MCP (`servidor:skill`, com cache), `SKILL.md` conferido por sha256 e tamanho, `dynamic` recusada; `{"$arquivo"}`/`{"$ref"}` no `mcp.chamar`, conteúdo só no envio e cópia em `.zylos/refs/<hex>`. | `crates/zylos-ferramentas/src/mcp_skills.rs`; `crates/zylos-ferramentas/src/mcp.rs` |
| 47.7 | "Meu mês" no cockpit e `zylos-cli resumo --meses N` (1, 3, 6, 12): pico, temas, custo por bot e 2 sugestões, só o que a identidade vê. | `apps/zylos-gateway/src/meu_mes.rs`; `apps/zylos-cli/src/resumo.rs`; `apps/zylos-cockpit/src/components/meu_mes.rs` |
| 47.8 | Perguntar aos dados: `dados.perguntar` sobre SQLite, Postgres e CSV, só leitura, um comando SELECT/WITH, funções que escapam barradas, 20 s de limite e painel HTML sem script com gráfico SVG. | `crates/zylos-ferramentas/src/dados.rs` |
| 47.9 | Artefato instalável como app: janela própria pelo Tauri, permissão de notificação por app e moldura isolada. | `apps/zylos-desktop/src-tauri/src/apps_artefato.rs`; `apps/zylos-cockpit/src/components/app_artefato.rs` |
| 47.10 | Comandos curtos `/enviar` (PR até o merge, prazo de vigia configurável, padrão 7 dias), `/vigiar` e `/conselheiro <modelo>`, com vigia que some no fim do prazo. | `apps/zylos-gateway/src/atalhos_pr.rs`; `crates/zylos-prs/src/estado.rs`; `apps/zylos-cockpit/src/components/comandos_contexto.rs` |
| 47.11 | Planilha própria completa (crate novo `zylos-planilha`, motor IronCalc em Rust): abas, fórmulas, xlsx, CSV, versões e desfazer; gráficos, congelar painéis e filtro "contém" na grade. Aceite no PC em 2026-12-19 (#455): testes verdes. | `crates/zylos-planilha`; `crates/zylos-ferramentas/src/planilha.rs`; `crates/zylos-planilha/src/grafico.rs`; `apps/zylos-gateway/src/planilhas_api.rs`; `apps/zylos-cockpit/src/components/planilha_grade.rs` |

## 3. Blockers Conhecidos

- 47.1: falta rodar uma entrevista de verdade no chat com modelo real e publicar a skill.
- 47.2: falta o mapa de 10 tarefas reais da pessoa dona do sistema. Os minutos já saem do uso real (`zylos automatizar uso` e o botão "Preencher com o meu uso"): são o tempo em que o zylos trabalhou, e a pessoa corrige se à mão demora mais.
- 47.3: falta rodar um lote real dividido pelo coordenador.
- 47.4: falta trocar o modelo padrão real no PC e publicar 1 skill aprovada da carta.
- 47.5: falta indexar uma planilha, uma apresentação e um PDF escaneado reais no PC com tesseract instalado.
- 47.6: falta um servidor MCP real com skills e arquivo de 100 MB no PC.
- 47.7: falta conferir o resumo de 1 mês real no PC contra a lista de execuções.
- 47.8: falta uma pergunta real com modelo real sobre uma planilha exportada e painel publicado como artefato; falta o Postgres real da pessoa dona do sistema com usuário só leitura.
- 47.9: falta instalar, abrir e permitir notificação no desktop Windows.
- 47.10: falta o `/enviar` de verdade num PR de teste até o merge pela fila.
- 47.11: nenhum blocker; aceite no PC em 2026-12-19 (#455).

## 4. Próximo Passo Esperado

1. Rodar uma entrevista de verdade no chat com modelo real (47.1) e publicar a skill gerada.
2. Montar o mapa de 10 tarefas reais da pessoa dona do sistema (47.2), quando os minutos do rastro (44.7) estiverem disponíveis.
3. Rodar um lote real dividido pelo coordenador (47.3).
4. Trocar o modelo padrão real no PC e publicar 1 skill aprovada da carta (47.4).
5. Indexar uma planilha, uma apresentação e um PDF escaneado reais no PC com tesseract instalado (47.5).
6. Testar um servidor MCP real com skills e um arquivo de 100 MB no PC (47.6).
7. Conferir o resumo de 1 mês real no PC contra a lista de execuções (47.7).
8. Fazer uma pergunta real com modelo real sobre uma planilha exportada, publicar o painel como artefato e testar o Postgres real da pessoa dona do sistema com usuário só leitura (47.8).
9. Instalar, abrir e permitir notificação no desktop Windows (47.9).
10. Rodar o `/enviar` de verdade num PR de teste até o merge pela fila (47.10).

## 5. Perguntas Abertas

Nenhuma no registro.
