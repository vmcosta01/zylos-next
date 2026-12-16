### 2026-12-16 — F50: peças ligadas ao uso (50.6, 50.8, 50.11)

Junta os PRs #367, #368 e #369 (base deste ramo) e liga cada peça a um ponto de uso.

| Item | Status | Evidência |
|---|---|---|
| 50.6 Revisão do plano em estágios | 🟡 | `POST /api/v1/planos/plano` aceita `estagios: {"ligado": true}` e `bot_revisor`; revisor igual ao `bot_forte` (ou ausente) é recusado antes de gastar; os estágios rodam na ordem e param no bloqueador; o resultado volta em `revisao_estagios` (com o custo somado); revisor que falha reprova e o plano já pago volta assim mesmo. Teste `plano_revisado_em_estagios_para_no_bloqueador` (provedor falso: escopo passa, decisões bloqueia, passos e pronto não rodam, o recorte de escopo não leva os passos). Falta: seletor no cockpit e rodada com modelo real. |
| 50.8 Desvio plano × código | 🟡 | `zylos evolucao desvio <plano.md> [caminhos]`: desvios por regra sobre os `.rs` acompanhados pelo git; sai com código 2 quando acha; `--json` dá a lista. Teste `desvio_por_regra_acha_funcao_ausente_e_atalho`. Falta: a parte com modelo (modelo incompleto, arquitetura diferente) e rodar no fim do laço de revisão da fila. |
| 50.11 Roteador de fluxos | 🟡 | `/ideia`, `/rascunho`, `/revisar` e `/executar` na primeira palavra viram o roteiro do fluxo (`apps/zylos-gateway/src/fluxos.rs`), antes de qualquer outra expansão (prompt MCP, comando salvo), então texto de fora nunca escolhe o fluxo. Sem comando, a tarefa segue como está. Testes em `fluxos.rs`. Falta: usar a rota por palavra (com confirmação) no cockpit. |

Código escrito por Claude (coordenação), revisado na GhostCLI por MiMo-V2.6-Pro, 6 achados conferidos:
- Corrigido: custo dos estágios já pagos se perdia quando o revisor falhava no meio.
- Descartados: tipos sem `Serialize` e módulo `desvio` ausente (já existem nos PRs base; compila); tarefa com espaço no começo (o comando já usa `split_whitespace`); expansão só num ponto de entrada (é o ponto por onde passam chat, `zylos -p` e canais); `exit(2)` no CLI (mesmo padrão de `zylos evolucao revisao`).
Simplificador Hy4-preview: 3 sugestões só de formatação, não aplicadas (o rustfmt decide).

Testes: `planos_gatilhos` 3/3, `fluxos` 2/2, `desvio_por_regra` 1/1, `estagios_plano` 7/7; clippy `-D warnings` em zylos-gateway, zylos-cli e zylos-agente limpo.
