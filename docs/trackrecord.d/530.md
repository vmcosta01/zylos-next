### 2026-12-24 — F79 (79.1 a 79.9): lições da construção dentro do zylos

- 🟡 79.1 Revisão conjunta do lote: `crates/zylos-prs/src/revisao_lote.rs`; o teste com dois PRs que só quebram juntos aponta o defeito antes do CI, e lote sem defeito não gera achado confirmado. aceite: falta um lote real com modelos reais.
- 🟡 79.2 Prazo para CI que não começa: `crates/zylos-prs/src/ci_parado.rs`; CI falso que nunca inicia é cancelado, tentado uma vez e vira aviso, sem merge. aceite: falta ver no GitHub real.
- 🟡 79.3 Reação a falha do modelo: `crates/zylos-pensar/src/falhas.rs` e `crates/zylos-agente/src/cerebro.rs`; um provedor falso para cada caso, tentativas limitadas (`crates/zylos-agente/tests/reacao_modelo.rs`). aceite: falta com modelo real.
- ✅ 79.4 Fase fechada só com prova: `xtask/src/trackrecord.rs`; fase de exemplo sem auditoria reprova e com os dois documentos passa. As fases antigas sem prova estão em `docs/deriva/trackrecord-base.txt`.
- 🟡 79.5 Trabalho duplicado: `crates/zylos-empresa/src/duplicado.rs` e `apps/zylos-gateway/src/coordenador.rs`; o segundo pedido do mesmo item é apontado e o só parecido passa. aceite: falta com modelo real.
- 🟡 79.6 Vigia de disco e memória: `crates/zylos-sandbox/src/recursos.rs` e `crates/zylos-sandbox/src/pesados.rs`; com leitura simulada abaixo do limite, um aviso só e o trabalho pesado espera. aceite: falta no Windows real.
- 🟡 79.7 Caixa do que só a pessoa faz: `crates/zylos-empresa/src/pendencias.rs`; três conversas registram, nenhuma notifica e a lista sai completa. aceite: falta com modelo real.
- 🟡 79.8 Atualizar sem derrubar trabalho: `apps/zylos-desktop/src-tauri/src/andamento.rs`; com execução ativa, o motor só encerra com a escolha da pessoa. aceite: falta no aplicativo instalado no Windows.
- 🟡 79.9 Busca em todas as conversas: `apps/zylos-gateway/src/busca_conversas.rs`, com projeto e data no resultado. aceite: falta com as conversas reais no PC.
