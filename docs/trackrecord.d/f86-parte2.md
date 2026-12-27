### 2026-12-26 — F86 (86.6 e 86.8): preencher, assinar e enviar no PJe com o sim da pessoa

- 🟡 **86.6 Preenchimento assistido.** `crates/zylos-juridico/src/tela_pje.rs` compara a tela com a pasta conferida e diz o próximo passo; fora da tela conhecida, para. A extensão do navegador (F87) executa e relê. aceite: falta a primeira petição no PJe verdadeiro, escolhida pelo dono.
- 🟡 **86.8 Assinar e enviar com o sim da pessoa.** `apps/zylos-gateway/src/protocolos_api/pje.rs`: o sim só entra pela porta da extensão, vale uma vez, por 10 minutos, para a pessoa que o recebeu, o selo da pasta e o botão mostrado (`protocolos_api/pje_testes.rs`). aceite: falta a primeira petição no PJe verdadeiro, com o token do dono.
- ✅ PJe simulado, com a extensão de verdade em Chromium: 17 situações com o resultado esperado. Nenhuma assinatura sem o sim, nenhuma repetida e nenhuma ciência de intimação.
- Limite conhecido: botão de assinar trocado por outro idêntico só é percebido depois do clique; a petição fica "não confirmado".

**Para a fila de merge:** trocar as linhas 86.6 e 86.8 pelas de baixo; F86 na tabela de fases: 8 tarefas, 2 ✅, 6 🟡, 0 ⬜, status 🟡. No resumo, 2 tarefas saem de não começadas para com código.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 86.6 | Preenchimento assistido. Abre uma janela do navegador, a pessoa entra e chega à… | 🟡 | (este PR) | `crates/zylos-juridico/src/tela_pje.rs`: compara a tela com a pasta conferida e, fora da tela conhecida, para; a extensão executa e relê; 17 situações do PJe simulado com o resultado esperado em Chromium. aceite: a primeira petição no PJe verdadeiro, escolhida pelo dono | Revisado por outros modelos via GhostCLI; achados conferidos no código |
| 86.8 | Assinar e enviar com o sim da pessoa. A pessoa entra no PJe e digita as senha… | 🟡 | (este PR) | `apps/zylos-gateway/src/protocolos_api/pje.rs`: o sim só entra pela porta da extensão e vale uma vez, por 10 minutos, para a pasta e o botão mostrados; no PJe simulado, nenhuma assinatura sem o sim nem repetida. aceite: a primeira petição no PJe verdadeiro, com o token do dono | Revisado por outros modelos via GhostCLI; achados conferidos no código |
