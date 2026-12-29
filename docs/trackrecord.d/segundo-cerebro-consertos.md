### 2026-12-29 — F89.4, 89.7 e 89.11: consertos do que a prova no PC achou

Defeitos 249, 257 e 258. Medidas em `evals/cerebro/RESULTADO.md`.

- 🟡 89.4c (defeito 249): a busca de conversas pelo sentido não tem mais nota mínima, que escondia a conversa certa, e o aviso da conversa importada saiu do índice (`apps/zylos-gateway/src/busca_conversas/sentido.rs`). No PC do dono, com o modelo de verdade, 39 de 40 perguntas inventadas trazem a conversa certa entre as 5 primeiras; em primeiro, 19 de 20 curtas e 5 de 20 frases. aceite: repetir no CI as 36 perguntas públicas (32 entre os 8 primeiros).
- 🟡 89.7 (defeito 257): o fato de uma empresa não vai para a página de outra, e vai para a da própria empresa com o nome por extenso (`crates/zylos-cerebro/src/escritor/lugar.rs`). No PC, com modelo real, nenhum fato trocado em 6 rodadas; a parte do nome por extenso só foi testada com modelo imitado. aceite: 30 fontes e 10 rodadas com modelo real no PC.
- 🟡 89.11 (defeito 258): esquecer um nome limpa também o que a evolução aprendeu, com as versões antigas (`crates/zylos-evolucao/src/conhecimento/esquecer.rs`). No PC, 9 citações no git viraram 0, os commits continuam lá e o desfazer aceita o id antigo; exportar e importar deu 37 arquivos iguais. aceite: prova num celular.
