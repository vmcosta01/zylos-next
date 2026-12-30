### 2026-12-30 — 85.8: o botão que corrige a tela não aciona mais o modo rascunho (defeito 311)

- ✅ 85.8 Telas ao vivo no chat. A correção pelo botão passou no PC com modelo real (a tabela continuou, com 3 linhas), mas o texto do botão tinha "escreva", e o bot entendia `/rascunho`.
  - O texto diz agora "corrija a tela", e os nomes dos campos vão numa linha citada, que o roteador de fluxo ignora: um campo `execucao` viraria pedido de execução (`apps/zylos-cockpit/src/components/tela_viva.rs`).
  - Teste: `pedido_de_corrigir_a_tela_nao_vira_fluxo` (`crates/zylos-agente/src/rota_fluxo.rs`).
