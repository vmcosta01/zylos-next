# HANDOFF F56 — Ideias da rodada de 40 repositórios

> **Situação em 2026-12-25:** 17 itens no registro: 16 concluídos ✅, 1 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F56 foi aprovada pela pessoa dona do sistema em 2026-12-11, com 17 itens, e o plano indica cerca de 58 dias de trabalho. O objetivo era aproveitar o que 40 repositórios, lidos no código em 2026-12-11, fazem melhor que o zylos, sem repetir o que o plano já tinha. A conferência no código mostrou que o laço já detecta repetição e conserta JSON de ferramenta, e que o cofre de marcadores de segredo do sandbox existia, mas não estava ligado a nenhum executor nem a um proxy de saída.
A análise e os créditos estão em `docs/reverse-engineering/rodada-40-repos-2026-12-11.md`, com fichas em `docs/reverse-engineering/rodada-40-repos/`. Só ideias foram adotadas: nenhum código foi copiado, porque Dulus é GPL e itsaplan é AGPL. A numeração F56 foi usada porque F53 a F55 já haviam sido usadas em outros PRs.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 56.1 | Site vira conector: gravar as chamadas do site (HAR) navegando uma vez e gerar ferramenta tipada como mod,aceita só após verificação explícita; testado no PC (Wikipédia) · aceite no PC 2026-12-23: busca de site público virou mod instalado e usado por um bot, com rede só para aquele site. | `apps/zylos-cli/src/rotina_mod.rs` |
| 56.2 | Recibo antes de gravar memória/skill, com trecho da conversa (posição + hash) exigido pelo `write_gate.rs` e pelo curador da F33. | — |
| 56.3 | Memória com origem (a pessoa dona do sistema disse / fonte / deduzido / resumo) e validade; vencida volta com aviso. | — |
| 56.4 | Turnos dobráveis e reversíveis comandados pelo modelo, com grafo de trabalho (objetivo/achado/hipótese); aceite real 2026-12-12: acerto 16/20 contra 5/20, meta de tokens não atingida · aceite no PC 2026-12-18 com modelo real, 18/12: ligado gastou 55,8% menos tokens de entrada e acertou 9/10 contra 1/10 do desligado. | `examples/19_dobras_turnos.rs` |
| 56.5 | Linha de base congelada antes de reescritas grandes, com estado e testes gravados. | — |
| 56.6 | Revisão com prova no PR: marcador oculto (veredito, revisores, commit) + check de CI que barra commit não revisado, revisor único ou "precisa discutir"; só informa até `ZYLOS_REVISAO_OBRIGATORIA=sim`. | — |
| 56.7 | Especificação com mudanças revisáveis (acrescenta/altera/remove, cenários quando/então), aprovadas antes do código e conferidas depois. | — |
| 56.8 | Catálogo único de operações (nome, permissão, risco) que gera API HTTP e MCP; MCP repassa à API; execução fixa a versão do mod/skill usado. | — |
| 56.9 | Rodízio das 3 chaves GhostCLI em `zylos-pensar`: limite marca espera (pedida ou crescente) e passa à próxima; todas esgotadas geram cartão. | — |
| 56.10 | Avisar só quando a pessoa dona do sistema está ausente (>90 s sem sinal do cockpit/desktop) antes de mandar ao Telegram/celular. | — |
| 56.11 | Aprender com sessões de Claude Code/Codex/Cursor do PC: propostas de memória/skill com origem e recibo, só local, chaves mascaradas, aprovação item a item. | — |
| 56.12 | Proxy de saída que injeta a credencial real: cofre de marcadores ligado aos executores e a um proxy no `zylos-egress`; regras de negar, política testada antes de valer, log por versão da política, aviso de credencial em tráfego não inspecionado; aceite real no PC (Windows). | `zylos-sandbox/src/segredos.rs` |
| 56.13 | Harness mínimo (prompt curto + só bash) como régua nos benchmarks F25/F36, com rastro sem perda que reconstrói cada pedido; 21/12 com Sonnet 5.5: completo 12/12, mínimo 8/12. | — |
| 56.14 | Testar a chave da integração com chamada grátis antes de salvar; tabela de preços de modelos atualizada toda semana, com data de atualização. | — |
| 56.15 | Regras de arquitetura (quem pode depender de quem) checadas no CI via `cargo metadata`. | `arquitetura.toml`, `examples/tests/arquitetura.rs` |
| 56.16 | Pacote de reforços do laço: ID inventado encerra o turno; busca sem fato novo encerra; humano assumiu = parada; ferramenta só para a tela; resultado compacto por padrão; heartbeat separado de cron; sessão de código com estado; cada um com teste que falha antes e passa depois. | — |
| 56.17 | Testes de teclado/acessibilidade por padrão (setas, tab, digitar para buscar) nos componentes do cockpit. | — |

## 3. Blockers Conhecidos

- 56.13: código pronto, falta prova em uso real. O registro mostra o resultado do teste de 21/12 com Sonnet 5.5 (completo 12/12, mínimo 8/12), mas o aceite esperado é o relatório A/B de custo e acerto dos dois modos nas tarefas padrão, e o registro não confirma esse relatório.
- Os demais 16 itens estão ✅ concluídos com prova no registro, sem blocker registrado.

## 4. Próximo Passo Esperado

1. Completar a prova em uso real do item 56.13: gerar o relatório A/B de custo e acerto dos dois modos (harness completo e mínimo) nas tarefas padrão dos benchmarks F25/F36.
2. Confirmar, no registro, que o relatório A/B do item 56.13 foi produzido e que o item pode passar de 🟡 para ✅.
3. Revisar a fase como um todo, conferindo se os 17 itens estão todos ✅ antes de encerrar a F56.

## 5. Perguntas Abertas

Nenhuma no registro.
