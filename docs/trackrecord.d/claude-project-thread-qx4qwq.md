### 2026-12-27 — F92.2 e F92.3: nenhuma peça esquecida e a ordem de leitura dos autos

- 🟡 **92.2.** `crates/zylos-juridico/src/cobertura.rs` compara a lista de peças com os trechos citados na resposta e com o que foi entregue ao modelo (rastro da execução). `Ferramenta::ao_concluir` deixa a ferramenta acrescentar isso à resposta final, sem depender do modelo; saída encurtada pelo laço não conta como leitura. Provas: `crates/zylos-juridico/tests/leitura_dos_autos.rs` (10 autos fictícios, cada peça retirada uma por vez), `pje/testes.rs` (tribunal simulado) e `crates/zylos-agente/tests/acrescimo_da_ferramenta.rs`. aceite: falta a rodada com modelo de verdade.
- 🟡 **92.3.** `crates/zylos-juridico/src/roteiro_leitura.rs`: ordem por tipo e data, motivo e trocas do modelo conferidos contra a lista. Provas nos mesmos 10 autos. aceite: falta a ordem esperada escrita por outro modelo e a rodada com modelo de verdade.
- Uso e problemas: `runbooks/rb-zylos-juridico.md`, seção 8.
- Escrito por Claude Opus 5.6. Revisão por outro modelo: pendente.
