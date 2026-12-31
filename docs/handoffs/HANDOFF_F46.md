# HANDOFF F46 — Ideias do harness em Rust do openworker

> **Situação em 2026-12-25:** 10 itens no registro: 7 concluídos ✅, 3 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F46 foi aprovada pelo Victor em 2026-12-10, com 10 itens, e tem como objetivo aproveitar do harness em Rust do openworker apenas o que serve para uso pessoal e local, já que a parte Python já foi aproveitada em outras fases. A análise de referência estáem `docs/reverse-engineering/openworker-harness-2026-12-09.md`, e o código MIT trazido quase direto leva crédito.

Os itens de prioridade P1 são os erros de provedor sanitizados, a parada de emergência e a concessão com prazo no controle do computador, a reconexão de sessão por cursor, o `apply_patch` em vários arquivos que desfaz tudo se falhar e a recuperação da conversa depois de reiniciar o desktop. Os itens de prioridade P2 são o escritor de rastro em thread própria, a identidade do host por digest na sessão longa, a entrega de código por git bundle verificado, a permissão de publicar só em prefixos de ramo com prazo e os artefatos locais com SHA-256 e retomada.

A ordem prevista foi começar por 46.1 e 46.4, depois 46.2 e 46.6, em seguida 46.3 e, por fim, os itens P2 (46.5, 46.7 a 46.10). A fase também prevê acréscimos a itens existentes em 43.4, 14.3, 37.3, 18.6 e 34.17, sem criar protocolo próprio para upload retomável.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 46.1 | Erros de provedor sanitizados, com tipo próprio sem corpo cru nem chave, `x-request-id` só alfanumérico e sem a chave, e retry só com `retry_after` explícito | `zylos-pensar/src/falhas.rs` (`trecho_seguro`, `id_pedido`); `falhas::testes_46_1` (6 testes) |
| 46.2 | Parada de emergência e concessão com prazo no controle do computador, com `prazo_min` e `Maquina::modificador_apertado` | `apps/zylos-desktop/src-tauri/src/computador/`; testes `liberacao_vence_no_prazo`, `modificador_da_pessoa_bloqueia_mouse_e_teclado` |
| 46.3 | Reconexão de sessão por cursor com aviso de lacuna, com eventos numerados, diário e `EventBus::retomar` com `Lacuna` | `crates/zylos-live-comm/src/event_bus.rs`; `/events` e `/ws` com cursor |
| 46.4 | `apply_patch` em vários arquivos que desfaz tudo se falhar, com 13 testes, inclusive `dez_trechos_falha_no_quinto_volta_tudo` | `zylos-ferramentas/src/patch.rs`; `patch::testes` |
| 46.5 | Escritor de rastro em thread própria com fila limitada e contador de descartes, com `FilaOtlp` limitada que descarta e conta | `crates/zylos-agente/src/rastro.rs`; `GET /api/v1/rastro/otlp/estado` |
| 46.6 | Desktop recupera a conversa depois de reiniciar, com marca de execução pendente que religa a resposta ao reabrir a conversa | `apps/zylos-cockpit/src/components/resposta_pendente.rs`; aceite no PC 2026-12-23 (#508) |
| 46.7 | Identidade do host por digest na sessão longa, com `.zylos/sessao/host.json` contendo hashes de bot, rede e tenant, e `sessao.iniciar` recusando host diferente | `crates/zylos-agente/src/sessao_longa.rs` |
| 46.8 | Entrega de código por git bundle verificado, com exportar e importar git bundle com SHA-256, marcador e `--ff-only` (4 testes) | `crates/zylos-agente/src/pacote_git.rs` |
| 46.9 | Permissão de publicar só em prefixos de ramo, com prazo, com concessão de publicação por prefixo de ramo, prazo e revogação | `crates/zylos-prs/src/concessao.rs` |
| 46.10 | Artefatos locais com SHA-256 e retomada, com `Gravador` com `.parcial`, manifesto, retomada e SHA-256 conferido | `crates/zylos-artefatos/src/lib.rs` |

## 3. Blockers Conhecidos

- 46.2: falta prova em uso real do aceite: Esc em menos de 500 ms com agente travado e modificadores reais no Windows do PC.
- 46.5: cartão dos descartes pronto na aba Sentinel; falta vê-lo com um coletor OTLP real.
- 46.9: ligada à fila de PRs (`zylos-cli prs conceder`); falta a prova em uso real no PC.

Os demais itens estão concluídos com prova no registro e não têm blocker registrado.

## 4. Próximo Passo Esperado

1. Validar 46.2 no Windows do PC: Esc encerra o controle em menos de 500 ms com agente travado e modificadores reais.
2. Validar 46.5 no cockpit: descartes do escritor de rastro aparecem no cartão da aba Sentinel.
3. Provar a 46.9 na fila do PC: envio fora do prefixo recusado e revogação valendo na hora.
4. Confirmar no registro os três itens acima como concluídos com prova, mantendo os demais como estão.

## 5. Perguntas Abertas

Nenhuma no registro.
