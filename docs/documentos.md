# Documentos e memória por significado (RAG)

O Zylos indexa documentos e busca neles **por palavras e por significado** ao mesmo tempo.
Cada busca roda duas listas e junta as duas:

- **Palavras (BM25)**: acha o termo exato, siglas, códigos e nomes próprios.
- **Significado (vetores)**: acha sinônimos e frases parecidas, mesmo sem a palavra igual.
- **Fusão (RRF)**: um trecho bem colocado nas duas listas sobe. Cada resultado diz por onde
  veio (`por_palavras`, `por_significado`), para você saber o motivo da escolha.

## Formatos

Markdown, texto, reStructuredText, HTML, DOCX e PDF. O PDF precisa do comando `pdftotext`
(pacote `poppler-utils`). Os documentos são partidos em pedaços de cerca de 900 caracteres
com 150 de sobreposição, respeitando os títulos: cada pedaço sabe a seção de onde veio.

## Embeddings

| Variável | O que faz |
| --- | --- |
| `ZYLOS_EMBEDDINGS_URL` | Base de um serviço no formato OpenAI (`.../v1`), como OpenAI, Ollama, LM Studio ou vLLM. |
| `ZYLOS_EMBEDDINGS_MODELO` | O modelo, por exemplo `text-embedding-3-small` ou `nomic-embed-text`. |
| `ZYLOS_EMBEDDINGS_CHAVE` | A chave, quando o serviço pede. |
| `ZYLOS_DOCUMENTOS_DIR` | Onde fica o índice (padrão `~/.zylos/documentos`). |
| `ZYLOS_MEMORIA_SIMILARIDADE` | Similaridade mínima para a memória achar por significado (padrão 0.45). |

Sem `URL` e `MODELO`, o Zylos usa embeddings locais por *hashing* de palavras e trigramas:
funcionam sem rede e sem chave, acham variações da mesma palavra ("contrato", "contratual"),
mas não sinônimos de verdade. Para sinônimos, aponte para um modelo de embeddings.

Cada coleção guarda o modelo com que foi indexada. Se você trocar o modelo, adicionar
documentos falha com um pedido para reindexar; a busca por palavras continua funcionando.
`POST .../reindexar` refaz os vetores com o modelo atual.

## Para os bots

Ative a família `memoria` no `[ferramentas]` do bot:

- `documentos.importar {caminho, colecao}`: indexa um arquivo ou uma pasta do espaço de trabalho.
- `documentos.buscar {consulta, colecao, limite}`: devolve os trechos, com documento e seção.
- `memoria.buscar` passa a achar também por significado o que o bot guardou com `memoria.lembrar`.

## API

| Rota | O que faz |
| --- | --- |
| `GET /api/v1/documentos/colecoes` | Coleções, com modelo e totais. |
| `GET /api/v1/documentos/colecoes/:col` | Documentos da coleção. |
| `DELETE /api/v1/documentos/colecoes/:col` | Apaga a coleção. |
| `POST /api/v1/documentos/colecoes/:col/documentos` | `{nome, texto}` ou `{nome, base64}`; o formato vem do nome. Texto igual não reindexa. |
| `DELETE /api/v1/documentos/colecoes/:col/documentos?nome=...` | Tira um documento. |
| `POST /api/v1/documentos/colecoes/:col/buscar` | `{consulta, limite}`. |
| `POST /api/v1/documentos/colecoes/:col/reindexar` | Refaz os vetores. |
| `POST /api/v1/documentos/colecoes/:col/importar-rastreio` | `{crawl_id}`: indexa as páginas de um rastreamento, uma por URL. |

Exemplo: rastrear a documentação de um produto e perguntar a ela.

```bash
curl -X POST localhost:8080/api/v1/crawl -d '{"url": "https://docs.exemplo.com/", "profundidade": 3}'
curl -X POST localhost:8080/api/v1/documentos/colecoes/produto/importar-rastreio -d '{"crawl_id": "..."}'
curl -X POST localhost:8080/api/v1/documentos/colecoes/produto/buscar -d '{"consulta": "como cancelar a assinatura"}'
```

No cockpit, a aba **Documentos** faz o mesmo: escolher a coleção, colar um documento,
importar um rastreamento, reindexar e buscar.

## Qualidade

`crates/zylos-rag/tests/busca.rs` indexa toda a pasta `docs/` e faz perguntas com resposta
conhecida. O teste exige acerto em 5 de pelo menos 80% com os embeddings locais.
