# Avaliação da busca (F22.6)

Gerado por `ZYLOS_ATUALIZAR_DOCS=1 cargo test -p zylos-rag --test avaliacao` com o modelo em `ZYLOS_MODELOS_DIR`.

200 perguntas em português sobre 25 documentos do zylos (634 pedaços). Acerto = o trecho anotado está num dos 5 primeiros pedaços.

| Embeddings | acerto@1 | acerto@5 | MRR@10 | ms/consulta (média) | ms/consulta (p95) |
|---|---|---|---|---|---|
| `multilingual-e5-large-q8 + jina-reranker-v2-base-multilingual-q8` (padrão) | 60.0% | **88.0%** | 0.712 | 2483.9 | 2635.0 |
| `hash-512` (sem modelo) | 27.5% | 53.5% | 0.383 | 0.9 | 1.1 |

Meta do plano: ≥ 85% no top 5 com o modelo local.

Perguntas que ficaram fora do top 5 com o modelo local: 42, 43, 44, 47, 54, 57, 59, 62, 65, 67, 95, 99, 108, 116, 118, 123, 126, 149, 159, 161, 178, 179, 189, 191.
