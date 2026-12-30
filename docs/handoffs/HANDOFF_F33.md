# HANDOFF F33 — Evolução, aprendizado, assimilação e correção

> **Situação em 2026-12-25:** 27 itens no registro: 8 concluídos ✅, 19 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A F33 faz o zylos aprender, lembrar, corrigir e pesquisar sozinho, no estilo doHermes Agent, mas com portão de avaliação, registro e volta atrás. A pessoa dona do sistema aprovou em 02/12/2026 o nível 1 de autonomia, com resumo diário, e o teto de US$ 0,30 por dia para o aprendizado. Código convertido vira plugin Rust/WASM isolado e só entra no núcleo por PR aprovado.

A fase tem quatro trilhas. A trilha A, aprender sozinho, usa o crate `zylos-evolucao`, com repositório de conhecimento versionado em git, revisor de memória e de skills, curador ocioso, minerador de erros e pesquisador proativo. A trilha B, assimilador, converte skills, plugins, conectores e repositórios de fora em funções nativas em Rust, com entrada segura, gravação no sandbox, porte para WASM e testes diferenciais. A trilha C corrige pelos documentos, com índice do manifesto em 5 famílias e ciclo de correção com o pacote de método da 34.9. A trilha D faz o zylos melhorar o próprio código, com teto separado de US$ 2 por dia, no máximo 3 PRs abertos ao mesmo tempo e só 1 com função grande nova.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 33.1 | Crate `zylos-evolucao` e repositório de conhecimento versionado, cada mudança um commit com evidência no ledger (F14) | `zylos_evolucao::conhecimento` |
| 33.2 | Revisor de memória depois de cada conversa, em três camadas (34.20) | `zylos_evolucao::revisor` e `memoria` |
| 33.3 | Revisor de skills e curador ocioso (absorve a 32.6), contadores `use`/`view` | `zylos_evolucao::curador` e `revisor`; `crates/zylos-evolucao/tests/evolucao.rs`, `revisor.rs` |
| 33.4 | Portão de avaliação = laço da 34.18 com `heldout` e juiz diferente | `zylos_evolucao::portao`; `crates/zylos-evolucao/tests/portao.rs` |
| 33.5 | Minerador de erros (32.3) com fixtures e contrato offline (34.2) | `zylos_evolucao::minerador` |
| 33.6 | Pesquisador proativo (32.1, 32.7) | `zylos_evolucao::pesquisador` |
| 33.7 | Aba Evolução no cockpit e resumo diário | `apps/zylos-gateway/tests/evolucao_api.rs` |
| 33.8 | Orçamento diário (US$ 0,30) e níveis de autonomia | `zylos_evolucao::orcamento` e `autonomia`; `crates/zylos-evolucao/tests/evolucao.rs`, `vetos.rs` |
| 33.9 | Assimilador: entrada segura e gravação no sandbox (34.4) | `zylos_assimilator::entrada`; `crates/zylos-assimilator/tests/ponta_a_ponta.rs` |
| 33.10 | Porte para plugin Rust/WASM (WIT) no `zylos-sandbox` | `crates/zylos-assimilator/tests/plugin_wasm.rs` |
| 33.11 | Testes diferenciais e self-test de portes errados (34.4) | `zylos_assimilator::gate` e `selftest`; `crates/zylos-assimilator/tests/hermes_lote1.rs`, `hermes_lote2.rs`, `qwen_mm_*.rs` |
| 33.12 | Cartão de aprovação e promoção ao núcleo por PR | `assimilador_api.rs`; `assimilador_panel.rs`; `apps/zylos-gateway/tests/assimilador_api.rs` |
| 33.13 | Conectores declarativos via `zylos-integrations`; CLIs via `--help` (34.8) | `zylos_integrations::openapi::de_openapi`; crate `zylos-cli-skill-gen` |
| 33.14 | Índice dos documentos do manifesto em 5 famílias | Crate `zylos-documentos` (`familia`, `indice`, `catalogo`); `docs/INDICE.md`; rota `GET /api/v1/manifesto/documentos`; `apps/zylos-gateway/tests/manifesto_api.rs` |
| 33.15 | Ciclo de correção pelos documentos com o pacote de método (34.9) | `zylos_documentos::pecas`; `correcao_api.rs`; `crates/zylos-documentos/tests/pecas.rs`; `apps/zylos-gateway/tests/manifesto_api.rs` |
| 33.16 | Auditor noturno de deriva entre documento e código | `deriva`; `cargo xtask deriva`; `docs/deriva/base.txt`; `noturno.yml`; rota `GET /api/v1/manifesto/deriva` |
| 33.17 | Skills de documentos do Hermes como primeiro lote do assimilador | Passada única de 2026-12-08 contra o master |
| D.1 | Teste existente editado num PR vai para revisão à parte, nunca em lote (O2) | `trilha_d::revisao_exigida`; `crates/zylos-evolucao/src/trilha_d.rs` |
| D.2 | Selo do conjunto separado (`heldout`) conferido antes de cada avaliação (O6) | `trilha_d`; `crates/zylos-evolucao/tests/minerador.rs` |
| D.3 | Caçador noturno de falhas com juiz de outra família (O1) | `zylos_evolucao::cacador`; `crates/zylos-evolucao/src/cacador.rs` |
| D.4 | Para quando a mesma assinatura de erro se repete duas vezes (O3) | `cacador`; `crates/zylos-evolucao/src/cacador.rs` |
| D.5 | O relatório diz o que não rodou (O4) | `estado/cacador/<dia>.json`; `crates/zylos-evolucao/src/cacador.rs` |
| D.6 | Afirmações conferidas no disco e com `cargo check` antes do juiz (O7) | `cacador`; `crates/zylos-evolucao/src/cacador.rs` |
| D.7 | Backlog de melhorias e no máximo um PR rascunho por vez | `zylos_evolucao::melhorias`; `crates/zylos-evolucao/src/melhorias.rs` |
| D.8 | Ideia em 3 linhas antes de função grande | `melhorias::Ideia`; `crates/zylos-evolucao/src/melhorias.rs` |
| D.9 | Tela nova com capturas antes e depois (computador e celular, claro e escuro) | `melhorias`; `crates/zylos-evolucao/src/melhorias.rs` |
| D.10 | Sai de rascunho só com 3 revisões limpas de 2 famílias de modelo (O5) | `melhorias::pode_sair_de_rascunho`; `crates/zylos-evolucao/src/melhorias.rs` |

## 3. Blockers Conhecidos

- 33.3: código pronto, falta prova em uso real. Aceite pendente: rodar o curador ocioso com skills reais.
- 33.4: código pronto, falta prova em uso real. Aceite pendente: um laço real com modelo no PC.
- 33.7: código pronto, falta prova em uso real. Aceite pendente: abrir a aba no app e receber o resumo pelo canal.
- 33.8: código pronto, falta prova em uso real. Aceite pendente: conferir o gasto real de um dia.
- 33.9: código pronto, falta prova em uso real. Aceite pendente: gravar uma skill de fora real dentro do sandbox.
- 33.10: código pronto, falta prova em uso real. Aceite pendente: um agente usar um plugin portado numa conversa real.
- 33.11: código pronto, falta prova em uso real. Aceite pendente: porte novo de fora passando 100% com modelo real.
- 33.12: parcial. A promoção ao núcleo por PR não tem código próprio. Aceite pendente: promoção ao núcleo por PR e um ciclo real aprovado.
- 33.15: falta prova em uso real. Aceite pendente: rodar com modelo de verdade (GhostCLI no PC) contra um incidente real.
- 33.16: falta prova em uso real. Pendente: o job do noturno rodar uma vez.
- 33.17: código pronto, falta prova em uso real. As três leituras são as ferramentas `documentos.ler_word`, `documentos.ler_powerpoint` e `documentos.ler_excel`. Ficam de fora, com erro claro, os modos do original que gravam as imagens numa pasta (`--images`) e listam as alterações controladas do Word (`--revisions`).
- D.1: código pronto, falta prova em uso real. Aceite pendente: um PR real da trilha D passar pelo veredito.
- D.2: código pronto, falta prova em uso real. Aceite pendente: uma noite real com o selo ativo.
- D.3: código pronto, falta prova em uso real. Aceite pendente: uma noite real no PC com GhostCLI.
- D.4: código pronto, falta prova em uso real. Aceite pendente: noite real.
- D.5: código pronto, falta prova em uso real. Aceite pendente: ver o aviso chegar no Telegram.
- D.6: código pronto, falta prova em uso real. Aceite pendente: noite real.
- D.7: código pronto, falta prova em uso real. Aceite pendente: um PR rascunho aberto de verdade.
- D.8: código pronto, falta prova em uso real. Aceite pendente: a pessoa dona do sistema aprovar uma ideia real.
- D.9: código pronto, falta prova em uso real. Aceite pendente: capturas reais num PR de tela.
- D.10: código pronto, falta prova em uso real. Aceite pendente: ligar ao "pronto para revisão" num PR real.

## 4. Próximo Passo Esperado

1. Rodar o curador ocioso com skills reais para fechar o aceite da 33.3.
2. Rodar um laço real com modelo no PC para fechar o aceite da 33.4.
3. Abrir a aba Evolução no app e receber o resumo pelo canal para fechar o aceite da 33.7.
4. Conferir o gasto real de um dia para fechar o aceite da 33.8.
5. Gravar uma skill de fora real dentro do sandbox para fechar o aceite da 33.9.
6. Usar um plugin portado numa conversa real para fechar o aceite da 33.10.
7. Passar um porte novo de fora com 100% e modelo real para fechar o aceite da 33.11.
8. Implementar a promoção ao núcleo por PR e rodar um ciclo real aprovado para fechar a 33.12.
9. Rodar o ciclo de correção com modelo de verdade (GhostCLI no PC) contra um incidente real para fechar a 33.15.
10. Rodar o job do noturno uma vez para fechar a 33.16.
11. Um bot com modelo real achar e usar as três leituras de documentos (`documentos.ler_*`) para fechar a 33.17.
12. Rodar uma noite real no PC com GhostCLI para fechar os aceites de D.1 a D.6 e D.10.
13. Abrir um PR rascunho de verdade para fechar o aceite de D.7.
14. Submeter uma ideia de 3 linhas para aprovação da pessoa dona do sistema para fechar o aceite de D.8.
15. Incluir capturas reais num PR de tela para fechar o aceite de D.9.

## 5. Perguntas Abertas

Nenhuma no registro.
