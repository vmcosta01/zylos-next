# Avaliação da busca em figuras, tabelas e equações (34.7)

40 perguntas em português sobre 8 documentos inventados (4 DOCX e 4 PDF, 7 a 8 KB de texto cada):
17 têm a resposta numa tabela, 16 numa figura e 7 numa equação. Acerto = um dos 5 primeiros
trechos é do documento certo e contém tudo o que a pergunta pede.

| Leitura | Embeddings | acertos no top 5 |
| --- | --- | --- |
| antes (texto corrido, sem figuras nem equações) | hash, sem modelo | 16 de 40 |
| agora | hash, sem modelo | 25 de 40 |
| agora | `multilingual-e5-large` e `jina-reranker-v2` (padrão) | **35 de 40** |

A meta com os modelos é 32 de 40 (80%). A linha dos modelos saiu do job `rag-modelo` do CI em
2026-12-26 (linha `[figuras]` do log); na mesma rodada, o banco de 200 perguntas de texto seguiu em
88,0% no top 5.

Três perguntas de gráfico (3, 9 e 34) não têm como acertar só com a leitura local: o `tesseract`
não leu os números das barras. As perguntas ficaram no banco, contando como erro.

- `documentos/`: os arquivos. As figuras são imagens; as equações do DOCX são do próprio Word e as
  do PDF, texto comum.
- `lido/`: o que o zylos tirou de cada um, com o `zylos-pdf` e o tesseract 5.3. É o que o CI indexa, porque
  lá esses programas não estão instalados.
- `perguntas.jsonl`: a pergunta, o documento e os pedaços de texto que o trecho certo contém.

Para regravar `lido/`: `ZYLOS_ATUALIZAR_LIDO=1 cargo test -p zylos-rag --test avaliacao figuras::leitura`.
