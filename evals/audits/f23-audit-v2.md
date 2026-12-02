# Auditoria F23 "Cockpit sem casca", segunda auditoria independente (v2)

| Campo | Valor |
|---|---|
| Data | 2026-12-02 |
| Branch | `claude/project-thread-jqpu0l`, HEAD `b2753d2` (diff `ec29323...HEAD`) |
| Escopo | Tarefas 23.1 a 23.9, linhas 23.x do TRACKRECORD, `docs/cockpit-abas.md`, correções do lote 8 contra os 11 achados da v1 |
| Não rodado | Harness de navegador (CI "Cockpit no navegador (todas as abas)"; local deu 47/47 com axe, 5 abas "sem rota") |
| Aviso de ambiente | A árvore de trabalho está no meio de um `git merge` (`MERGE_HEAD` existe, `docs/TRACKRECORD.md` aparece `UU`, muitos arquivos staged de outra fase). Não é do F23 e não mexi; só o relatório é novo. Quem for commitar deve resolver o merge antes. |

## 1. Comandos rodados (`CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0`)

| Comando | Resultado |
|---|---|
| `cargo test -p zylos-cockpit --lib` | `ok. 267 passed; 0 failed` |
| `cargo test -p zylos-cockpit-navegador` | `ok. 1 passed` (`situacao_separa_real_sem_rota_e_erro`) |
| `cargo test -p zylos-gateway --lib -- skills_api execucoes_api::tests::resumo goals personalities` | `ok. 10 passed` (inclui `instaladas_listam_e_leem_as_pastas_dos_agentes`, `resumo_leva_o_pai_para_a_arvore_do_cockpit`, 3 de metas/tenant, 3 de personalidades) |
| `cargo test -p zylos-gateway --test rotas_com_identidade` | `ok. 2 passed` |
| `cargo test -p zylos-exemplos --test regras` | `ok. 2 passed` |

## 2. Mutação

Apaguei a linha `"pai_id": e.pai_id,` de `resumo()` (`apps/zylos-gateway/src/execucoes_api.rs:1498`) e rodei `execucoes_api::tests::resumo`.

- Resultado: `resumo_leva_o_pai_para_a_arvore_do_cockpit ... FAILED` (pânico em `execucoes_api.rs:1834`, o `assert_eq!(resumo(&filho)["pai_id"], "exec-pai")`). O teste novo morde de verdade.
- Restauração: como o índice do git está sujo pelo merge, `git checkout -- <arquivo>` restauraria do índice e não do HEAD. Por isso fiz cópia antes e voltei com `cp`; `cmp` confirma bytes idênticos e `git diff -- <arquivo>` ficou vazio. `git status` não mostra nada novo além deste relatório (o resto do status é o merge que já estava lá).

## 3. Situação dos achados da v1

| # | Achado v1 | Estado | Evidência |
|---|---|---|---|
| 1 | SOAR inventado e inventário sem coluna real/parcial/casca (média) | **Resolvido em parte, aceito** | `relatorio.rs:48-61` (`Aba::situacao`) e coluna "Situação" em `docs/cockpit-abas.md` (cabeçalho e 44 linhas). SOAR aparece como `sem rota`, junto com Logs, Voz, Temas e Colaboração. Teste unitário cobre real, sem rota, erro (`relatorio.rs` `tests`). Ressalva: a coluna só tem três valores e não distingue "casca" de "local legítimo" (a legenda diz "só faz sentido em aba local, como Temas; senão é casca"). A decisão fica manual. Os dados de exemplo continuam em `components/soar_dashboard.rs` e na linha 7 de `scripts/simulados_permitidos.txt` (F21, aceito pelo combinado). |
| 2 | Axe depende de variável opcional (média) | **Resolvido** | `navegador/src/main.rs:175-189`: sem `ZYLOS_NAV_AXE` o teste faz `bail!`, a menos que `ZYLOS_NAV_SEM_AXE=1` (imprime aviso). CI define `ZYLOS_NAV_AXE` (`ci.yml:467`). Não executei o binário; o comportamento está só no código lido. |
| 3 | Rotas de skills instaladas sem teste (média) | **Resolvido** | `skills_api.rs` agora separa `listar_instaladas` e `ler_instalada`; o teste `instaladas_listam_e_leem_as_pastas_dos_agentes` passou (lista, nome, descrição, pastas, corte em `MAX_INSTRUCOES` com UTF-8, pasta sem SKILL.md e nome inexistente dão `None`). Ressalva: testa as funções puras, não os handlers (`get_instaladas`/`get_instalada`, 404). Aceitável, os handlers só embrulham o resultado. |
| 4 | `pai_id` na lista sem teste (média) | **Resolvido** | `execucoes_api.rs:1820-1835`; a mutação acima prova que falha sem o campo. |
| 5 | Teclado só na aprovação (baixa) | **Aberto, aceito como baixa** | Nada mudou em `main.rs`; o plano 23.6 cita "chat e aprovação". Não há jornada de teclado no chat. O TRACKRECORD 23.6 não alega o chat, então não há afirmação falsa, mas a tarefa do plano fica incompleta. |
| 6 | Captura sem comparação (baixa) | **Aberto, aceito** | Continua artefato, sem regressão visual. Desvio de forma em relação ao plano ("captura de tela de referência"). |
| 7 | Linha do SOAR em `simulados_permitidos.txt` (baixa) | **Aceito com justificativa** | Linha 7 (`soar_dashboard.rs | fn sample_ | 3 | ... | F21`). Fora de escopo por decisão. |
| 8 | Estados no TRACKRECORD misturados 🟡/🔵 (baixa) | **Aberto** | Linhas 322-325 em 🟡 e 326-330 em 🔵; o texto 23.1 diz "44 abas" e o plano diz 41. Cosmético. |
| 9 | i18n não cobre `format!`/`.set`/texto do gateway (baixa) | **Aceito com justificativa** | Limite declarado no TRACKRECORD 23.8 e no código do detector. |
| 10 | Paleta de comandos e experimentais (info) | **Resolvido em parte**, ver N1 | `command_palette.rs`: `build_static_index(avancado)` filtra `t.experimental()`; teste `build_static_index_has_pages_and_commands` confere `Tab::ALL.len() - experimentais`. Rótulos pt/en acrescentados. Defeito de atualização em N1. |
| 11 | Alegações não reproduzidas (info) | **Aberto por limite de ambiente** | Contagens do TRACKRECORD que consegui conferir batem: cockpit 267 testes (linha 23.8), `goals_api` 4, `personalities_api` 3, `rastro_visual` 5 (v1). Tempos, "mordidas" e 47/47 dependem do Chrome e ficam com o CI. |

## 4. Novos achados

1. **Baixa. Paleta de comandos não acompanha o Modo avançado até recarregar.**
   `command_palette.rs:464`: `StoredValue::new_local(build_static_index(modo_avancado()))` roda uma vez, quando `CommandPalette` monta na raiz (`app.rs:295`, sempre montada). O checkbox da barra lateral (`collapsible_sidebar.rs:106-111`) só grava no `localStorage` e no sinal local, sem recarregar. Resultado: ligar o Modo avançado na mesma sessão não faz as abas experimentais aparecerem na paleta (e desligar não as tira) até recarregar a página. O TRACKRECORD 23.3 diz que "a paleta também esconde as experimentais fora do Modo avançado", o que vale só na partida. O teste cobre o filtro, não o ciclo de vida. Sugestão: construir o índice dentro do `Memo` que usa `avancado`, ou ler `modo_avancado()` ao abrir a paleta.
2. **Baixa. Rótulos da paleta ainda soltos.** `command_palette.rs`: `Tab::Threads => "Threads"`, `Tab::Chat => "Chat"`, `Analytics`, `Inbox` sem `t!`. São palavras iguais nos dois idiomas, e o detector de i18n só olha `view!`, então não quebra nada. Anotado só por completude.
3. **Info. TRACKRECORD desatualizado em um número.** Linha 23.3 cita "cockpit `--lib` 253 testes" e a 23.8, 267. A diferença é histórica (lotes diferentes), mas a 23.3 não foi atualizada depois do lote 8.
4. **Info. `situacao()` classifica por ausência de rota, não por conteúdo.** Uma aba com rota 200 que mostre dado inventado ainda sai "real" (ex.: uma aba que chame `/phase2/status` só para um contador). A coluna reduz mas não elimina o ponto cego já descrito na v1; o detector `regras` (F13.5) é a defesa e passa.

Nenhum achado alto ou médio novo. Não encontrei afirmação do TRACKRECORD 23.1 a 23.9 que o código ou os testes contradigam: Personalidades (`personalities_api.rs`), Skills (`skills_api.rs`, `benchmarks.rs` apagado), Documentos (`/documentos/colecoes` 200 no inventário), áreas e experimentais (`tabs.rs`), metas com escrita (`goals_api.rs`), `vivo.rs`, remoção de `PresenceIndicator`/`ConflictResolver` e da linha em `simulados_permitidos.txt`, `t!`/`tf!` e o detector de i18n, e `rastro_visual.rs` têm código e testes verificados.

## 5. Veredito

Os achados médios da v1 (2, 3, 4) estão resolvidos com teste que morde (mutação confirmada para o 4). O achado 1 está tratado no que o lote 8 prometia (coluna "Situação" marca SOAR como "sem rota"), e os dados de exemplo ficam com o F21 como combinado. Sobram pendências baixas (teclado no chat, captura sem comparação, paleta estática, estados do TRACKRECORD) que não negam o aceite da fase ("nenhum erro de console, nenhuma requisição falha"), implementado no harness e comprovado pelo CI, que não repeti.

Veredito: APROVADO
