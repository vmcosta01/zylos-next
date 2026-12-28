### 2026-12-28 — 85.8: a tela ao vivo mostra quando um campo não veio (defeito 244)

- 🟡 85.8 Telas ao vivo no chat. No teste no PC, a tabela saiu vazia e sem aviso: o bot leu `q.linhas`, e a ferramenta devolvia `dados.itens`.
  - O bot sabe o formato: depois do guia (`interface.tela`), o resultado de cada ferramenta que lê termina com os nomes dos campos que a `Query` recebe, sem os valores (`crates/zylos-ferramentas/src/interface.rs`, `crates/zylos-agente/src/lib.rs`). O exemplo do guia deixou de usar `linhas`.
  - A tela avisa: campo que a resposta não tem vira aviso no alto, com o botão "Pedir ao bot para corrigir" (`crates/zylos-telas/src/avaliar.rs`, `apps/zylos-cockpit/src/components/tela_viva.rs`). Lista vazia e campo opcional não avisam.
  - Testes: `crates/zylos-telas/tests/campo_que_faltou.rs`, `crates/zylos-agente/tests/campos_da_tela.rs` e a jornada "tela viva" do teste no navegador. Os 59 exemplos oficiais da openui continuam passando.
- Três erros do chat que o teste novo mostrou, corrigidos: fechar o chat logo depois de uma mensagem derrubava o cockpit; o campo da tela perdia o foco quando a conversa se redesenhava, e a tecla seguinte sumia; a rolagem chamava um chat já fechado. O teste no navegador passou em 6 rodadas seguidas (52 de 52 telas).
- Falta repetir no PC com um bot de verdade.
