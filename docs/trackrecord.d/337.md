### 2026-12-15 — F50: triagem do autor e laço de revisão ligados na fila

Continua o PR #333 (base deste ramo).

| Item | Status | Evidência |
|---|---|---|
| 50.3 Triagem do autor | 🟡 | Ligada: `zylos prs triar <pr> <id> consertar\|contestar\|escalar\|recusar [--motivo] [--gravidade]` (`triagem_autor::registrar`): o autor só sobe a gravidade; contestação fica em `Estado.contestacoes` e é julgada na próxima rodada em que os dois revisores leram o diff: achado não repetido sai dos abertos e vira lição (libera), repetido vira pergunta ao Victor; escalar e recusar deixam o achado aberto e bloqueando. Testes `contestacao_aceita_libera_e_vira_licao`, `contestacao_perdida_continua_aberto_e_pergunta`, `contestacao_espera_rodada_com_os_dois_revisores` e 4 de `registrar`. Falta: uso real na fila do PC. |
| 50.4 Laço com parada | 🟡 | Ligado em `revisao::revisar`: cada rodada nova revisada (não a reaproveitada, não a com os dois pulados) entra em `Estado.lacos`; consertos = abertos que a rodada fechou; quando o laço pede o Victor, `RegistroRevisao.pergunta` leva o motivo e o ciclo avisa uma vez por commit. Testes `cinco_rodadas_com_o_mesmo_achado_perguntam_na_quinta`, `rodada_pulada_nao_conta_no_laco`. Falta: uso real na fila do PC. |

Escrita na GhostCLI em conversas novas: GLM-5.3 (ligação na revisão) e DeepSeek-V4.1-Flash (`registrar` e o comando; a resposta veio sem quebras de linha e foi reescrita). Simplificador Hy4-preview (GPTAstra e Opus voltaram vazios): 1 bloco, recusado (só trocava `if let` por `matches!`). Revisão MiMo-V2.6-Pro, 8 achados conferidos no código:
- Corrigido: contestação era julgada até em rodada com revisor pulado (fechava o achado sem ninguém ler); agora espera uma rodada com os dois revisores. Erro de contestação vai ao log.
- Descartados: achado fechado por contestação contar como conserto (os consertos são calculados antes das contestações); rodada reaproveitada contar no laço (`revisar` devolve antes); motivo vazio (`validar` recusa, com teste); um aviso por commit nas rodadas seguintes (é o combinado); rebaixar no `registrar` (vem de `validar`, com teste).

Testes: zylos-prs 271 + 5 + 4 + 1; clippy `-D warnings` em zylos-prs e zylos-cli limpo.
