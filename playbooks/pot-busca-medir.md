# POT: qualidade da busca
**Versão:** 1.0.0 / **Data:** 2026-12-25 / **Runbook relacionado:** runbooks/rb-zylos-memoria-semantica.md

## 1. Propósito
Medir a qualidade da busca do zylos.
A busca usa palavras e significado.
A busca usa o índice do RAG.
O resultado mostra se a busca acha o trecho certo.

## 2. Quando executar
Execute depois de mudar o índice.
Execute depois de mudar o modelo de vetores.
Execute depois de mudar o reordenador.
Execute antes de trocar o modelo de vetores.

## 3. Procedimento
1. Baixe o modelo local.
`zylos-cli modelos baixar`
2. Confira se o modelo local está instalado.
`zylos-cli modelos estado`
3. Rode a avaliação de 200 perguntas.
`cargo test -p zylos-rag --test avaliacao`
4. Guarde a saída literal do comando.
5. Se quiser atualizar o resultado guardado, rode com a variável de ambiente.
`ZYLOS_ATUALIZAR_DOCS=1 cargo test -p zylos-rag --test avaliacao`
6. Confira o resultado em `evals/rag/RESULTADO.md`.

## 4. O que é medido
| Medida | O que significa |
|---|---|
| acerto@1 | A primeira resposta é do documento certo. |
| acerto@5 | Algum dos 5 primeiros é do documento certo. |
| MRR@10 | A posição do primeiro acerto nos 10 primeiros. |
| tempo por consulta | O tempo de cada consulta na avaliação. |

## 5. Metas
- Meta de acerto@5: 85% ou mais.
Origem: `crates/zylos-rag/tests/avaliacao.rs`.
Vale com o modelo local `e5-large` e o reordenador `jina-reranker-v2`.
- O hashing local roda sempre, como base de comparação.
Origem: `crates/zylos-rag/tests/avaliacao.rs`.

## 6. Registro
Guarde a saída literal do comando de avaliação.
Não estime número.
O relatório vai para `target/avaliacao-rag-<modelo>.json`.
Com `ZYLOS_ATUALIZAR_DOCS=1`, o comando também reescreve `evals/rag/RESULTADO.md`.
Guarde o arquivo `target/avaliacao-rag-<modelo>.json` junto com a saída.

## 7. Armadilhas
- Sem o modelo, os testes avisam e passam.
- Com `ZYLOS_EXIGIR_MODELO=1`, os testes falham sem o modelo.
- O CI liga `ZYLOS_EXIGIR_MODELO=1`.
- O corpus fica em `evals/rag/corpus/`.
- As perguntas ficam em `evals/rag/perguntas.jsonl`.
- O código não oferece um comando para isso: medir a busca sem o modelo local.

## 8. Itens cobertos
- 22.6: Conjunto de avaliação de 200 perguntas | ✅
- 22.3: Busca híbrida | ✅
- 22.1: Embeddings ONNX locais | ✅

## Ver também

- [Runbook: janela de contexto, compactação, retenção de saída de ferramentas, busca em saídas antigas, economia de tokens (zylos)](../runbooks/rb-zylos-contexto.md)
- [RB-zylos-memoria-semantica: Memória Semântica Local (F22)](../runbooks/rb-zylos-memoria-semantica.md)
