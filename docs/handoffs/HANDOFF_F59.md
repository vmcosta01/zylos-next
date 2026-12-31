# HANDOFF F59 — Método do rscode

> **Situação em 2026-12-25:** 11 itens no registro: 5 concluídos ✅, 6 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F59 foi aprovada pelo Victor em 2026-12-14, com 11 itens. O objetivo é trazer para o zylos o jeito como o rokartur/rscode mantém um projeto grande honesto: registro de andamento conferido pelo CI, orçamentos de desempenho com margem, telas comparadas com a foto aprovada e lints de segurança no workspace inteiro. O código de editor (GPUI, sintaxe, temas, extension host do VS Code) não entra.

A análise de referência está em `docs/reverse-engineering/rscode-2026-12-14.md`. O plano está na seção F59 de `docs/PLANO-100.md`. A ordem indicada é 59.4, 59.1, 59.3 e 59.2 primeiro (as réguas), e o restante junto com o item que cada um completa (32.13, 34.12, 41.4, F33 trilha B), com 59.8 e 59.10 quando houver folga. Crédito: ideias e trechos adaptados de rokartur/rscode (Apache-2.0), com aviso de origem no cabeçalho e no NOTICE quando houver código copiado.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 59.1 | `cargo xtask trackrecord` no CI reprova status fora de ✅/🟡/⬜/❌/🔵, 🟡 sem local do código e sem "aceite:", ✅ sem teste/evidência, ⬜ parado sem bloqueio dito, e resumo do topo diferente da soma das linhas; o resumo passa a ser gerado | `xtask/src/trackrecord.rs` (`cargo xtask trackrecord [--gerar] [--base]`), catraca `docs/deriva/trackrecord-base.txt` (217 linhas antigas: 🟡 sem «aceite:» e 3 ✅ sem evidência); 10 testes, um por defeito; `trackrecord_do_repositorio_passa` põe a checagem no CI pelo `cargo test -p xtask` |
| 59.2 | `orcamentos.toml` com alvo e margem por métrica, medido de fora do processo no runner do PC todo dia; carga alta da máquina invalida e repete a rodada sozinha; corrige o `docs/BENCHMARKS.md` | `xtask/src/orcamento.rs` + `docs/orcamentos.toml` + job noturno em `.github/workflows/noturno.yml`; rodado na nuvem com binários debug: 7 métricas dentro, alvo baixo deixa o comando vermelho; `docs/BENCHMARKS.md` corrigido |
| 59.3 | `cargo xtask capturas` compara cada aba do cockpit (claro e escuro) com a foto-base do repositório, limiar 0, serrilhado de fonte contado à parte, imagem da diferença anexada; a primeira rodada gera as fotos-base; mudança proposital atualiza a foto no mesmo PR | `xtask/src/capturas/comparacao.rs` + `xtask/src/imagem_diff.rs` + job "Telas iguais à foto aprovada" em `.github/workflows/ci.yml`; na nuvem 3 rodadas seguidas iguais nas 94 telas e uma cor de fundo trocada acusou 72 telas · #428: relógio fixo nas capturas, 94 fotos aprovadas com `procedencia.json` e até 8 pixels soltos aceitos |
| 59.4 | Lints de segurança no workspace inteiro: `undocumented_unsafe_blocks`, `await_holding_lock` e `allow_attributes_without_reason` como erro em `[workspace.lints]`, um por vez, só quando der zero achados; os 25 pacotes que não herdavam os lints do workspace passam a herdar; 157 `allow` com `reason`; SAFETY nos `unsafe` do Windows que faltavam; `unsafe_code` liberado por módulo onde há FFI | `Cargo.toml` `[workspace.lints.clippy]` com os 3 lints como `deny`; Clippy do workspace e do app desktop verdes no Linux (nuvem) |
| 59.5 | Leitor das marcas OSC 633/133 que sobrevive a pedaços cortados (limite de 10 MB por marca), linha de comando só "confiável" com o código secreto gerado na abertura, posições contadas desde o início do histórico, cauda UTF-8 guardada entre pedaços | `crates/zylos-acp/src/terminal.rs` (testes `marca_cortada_em_duas_leituras`, `marca_sem_o_codigo_nao_e_confiavel`, `ce_cedilha_cortado_nao_vira_substituto`) |
| 59.6 | Vigia de arquivos para os gatilhos: crate `notify`, janela fixa de 75 ms (criar+apagar se anulam, apagar pasta engole os filhos), pasta apagada e recriada volta a ser vigiada, limite de vigias do sistema vira aviso no cockpit, nunca queda | `crates/zylos-fluxos/src/vigia.rs` (janela 75 ms, criar+apagar anulam, pasta apagada engole filhos) + `apps/zylos-gateway/src/gatilhos_api.rs` (vigia por projeto, volta à varredura com aviso em `problemas`); testes rajada de 200 arquivos = 1 disparo e pasta recriada volta a disparar |
| 59.7 | Recarregar/atualizar não muda execução que já usa o mod; a versão nova vale da próxima; cockpit mostra "reinicie para usar a nova" | `crates/zylos-mods/src/gerente.rs` (`Gerente::fixar`, teste `mod_recarregado_no_meio_nao_muda_a_execucao`); aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Teste do mod recarregado no meio da execucao passou e cobre a regra. |
| 59.8 | Regras que dependem do sistema sem chamá-lo (nome de comando como `npm.cmd`, caminhos, aspas do shell, nome do serviço) recebem o sistema como parâmetro; o CI Linux testa as três versões | `crates/zylos-egress/src/sistema.rs` (teste `npm_vira_npm_cmd_so_no_windows`); aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Testes da logica de Windows (pathext, npm.cmd, pastas) passaram fora do Windows. |
| 59.9 | Tabela de portes do assimilador: por plugin portado (Qwen, Hermes), cada arquivo de origem com status (portado, conferido, fora por decisão com motivo e teste que prova a ausência, não se aplica), o que falta e o teste; `cargo xtask origem` mostra quais arquivos mudados na origem afetam qual parte portada | `xtask/src/origem.rs` (`cargo xtxt origem [--diff ARQ]`: confere os `PORTE.toml` e diz que parte portada cada mudança da origem afeta) + `PORTE.toml` nos 13 plugins portados (9 do Qwen-MM-Plugins e 4 do Hermes Agent, ex.: `crates/zylos-sandbox/plugins/qwen-mm-edu3/PORTE.toml`); testes tabela do edu3 completa e diff de teste nas linhas certas; rodado contra o Qwen-MM-Plugins atual |
| 59.10 | Testes que abrem janela (desktop E2E, capturas, celular) pegam uma trava antes; quem espera escreve uma vez "esperando o teste X"; trava órfã é tomada | `xtask/src/trava_tela.rs` (teste `dois_testes_de_tela_rodam_um_depois_do_outro`); aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Teste de dois testes de tela em sequencia passou, com trava orfa e limite de espera. |
| 59.11 | Chave que grava tudo que vai e vem numa sessão; método desconhecido responde erro tipado (não derruba a sessão) e entra numa contagem de "o que falta" | `crates/zylos-acp/src/rastro.rs` (ACP, MCP por stdio e por HTTP, cliente A2A; testes `metodo_inexistente_nao_derruba_a_sessao_e_conta`, `http_com_sessao_e_sse`, `rastro_do_fio_grava_pedido_e_resposta`); contagem em `GET /api/v1/protocolos/metodos-que-faltam` e no painel de integrações; aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Rastro por sessao nas duas direcoes e metodo inexistente sem derrubar a sessao passaram. |

## 3. Blockers Conhecidos

- **59.1 (🟡):** falta prova em uso real. Aceite: CI do PR verde com o teste do repositório; depois, um PR que suje uma linha fica vermelho. A primeira rodada achou 13 linhas quebradas (corrigidas) e o ⬜ da 54.4 escondido.
- **59.2 (🟡):** falta prova em uso real. Aceite: primeira rodada noturna no PC grava o TSV e os alvos são recalibrados com ela.
- **59.3 (🟡):** falta prova em uso real. Aceite: fotos-base geradas pelo CI e job verde com elas.
- **59.4 (🟡):** falta prova em uso real. Aceite: clippy do CI verde, inclusive o job Desktop no Windows (código só do Windows não compila no Linux).
- **59.5 (🟡):** falta prova em uso real. Aceite: usar o leitor nos terminais persistentes da 32.13.
- **59.6 (🟡):** falta prova em uso real. Aceite: gatilho de arquivo real no PC (Windows) com checkout grande.
- **59.7 (✅):** concluído com prova. Aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Teste do mod recarregado no meio da execucao passou e cobre a regra.
- **59.8 (✅):** concluído com prova. Aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Testes da logica de Windows (pathext, npm.cmd, pastas) passaram fora do Windows.
- **59.9 (✅):** concluído com prova. Sem bloqueio registrado.
- **59.10 (✅):** concluído com prova. Aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Teste de dois testes de tela em sequencia passou, com trava orfa e limite de espera.
- **59.11 (✅):** concluído com prova. Aceite no PC 2026-12-18 (#438): testes do master 1d1a44d9: Rastro por sessao nas duas direcoes e metodo inexistente sem derrubar a sessao passaram.

## 4. Próximo Passo Esperado

1. Rodar a primeira rodada noturna no PC para 59.2, gravar o TSV e recalibrar os alvos com ela.
2. Gerar as fotos-base pelo CI para 59.3 e confirmar o job verde com elas.
3. Confirmar o clippy do CI verde para 59.4, inclusive o job Desktop no Windows.
4. Usar o leitor de marcas OSC 633/133 nos terminais persistentes da 32.13 para fechar 59.5.
5. Testar um gatilho de arquivo real no PC (Windows) com checkout grande para fechar 59.6.
6. Confirmar o CI do PR verde com o teste do repositório para 59.1 e verificar que um PR que suje uma linha fica vermelho.

## 5. Perguntas Abertas

Nenhuma no registro.
