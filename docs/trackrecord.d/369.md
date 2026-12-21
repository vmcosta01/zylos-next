### 2026-12-16 — F50.11: roteador de fluxos

| Item | Status | Evidência |
|---|---|---|
| 50.11 Roteador de fluxos | 🟡 | `zylos_agente::rota_fluxo::rotear`: escolhe ideia, rascunho, revisão ou execução, nesta ordem de pistas: comando na primeira palavra (`/ideia`, `/rascunho`, `/revisar`, `/executar`); palavras da própria mensagem (sem blocos entre cercas nem linhas citadas com `>`; revisar vence executar; palavra negada como "não execute" não conta; "rode" só como palavra inteira); o TIPO dos anexos (código ou plano → revisão); senão ideia. O texto dos anexos nunca é lido. Execução escolhida por palavra pede confirmação. 7 testes, incluindo "instrução plantada num documento não muda a rota". Falta: ligar ao chat do cockpit/Telegram. |

Escrita na GhostCLI: rascunho GLM-5.3 (a primeira palavra que casasse vencia, então "rode e revise" ia para execução; reescrito com prioridade por regra). Revisão MiMo-V2.6-Pro, 6 achados conferidos:
- Corrigidos: "não execute" ia para execução; "execução"/"aplicação" não casavam; "/executar." não era comando; "rodeio" casava "rode"; cerca ``` sem fechar escondia o resto da mensagem.
- Mantido de propósito: revisão vence execução quando as duas aparecem (documentado no código).

Testes: zylos-agente `rota_fluxo` 7/7; clippy `-D warnings` em zylos-agente limpo.
