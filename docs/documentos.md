# Documentos e memória por significado (RAG)

O Zylos indexa documentos e busca neles **por palavras e por significado** ao mesmo tempo.
Cada busca roda duas listas e junta as duas:

- **Palavras (BM25)**: acha o termo exato, siglas, códigos e nomes próprios.
- **Significado (vetores)**: acha sinônimos e frases parecidas, mesmo sem a palavra igual.
- **Fusão (RRF)**: um trecho bem colocado nas duas listas sobe. Cada resultado diz por onde
  veio (`por_palavras`, `por_significado`), para você saber o motivo da escolha.
- **Reordenador**: os 20 primeiros da fusão são lidos de novo por um modelo que olha a
  pergunta e o trecho juntos (cross-encoder) e dá uma nota de relevância
  (`nota_reordenador`). A ordem final mistura essa nota com a posição da fusão.

## Formatos

Markdown, texto, reStructuredText, HTML, DOCX e PDF. O PDF precisa do comando `pdftotext`
(pacote `poppler-utils`). Os documentos são partidos em pedaços de até 800 caracteres
(~200 tokens) com 120 de sobreposição, seguindo a estrutura: títulos de Markdown (um
`# comentário` dentro de bloco de código não conta), parágrafos e páginas de PDF. Cada
pedaço sabe a seção (`Instalação > Docker`) e a página de onde veio, para a citação.

A busca por palavras usa as raízes (stemmer Snowball do português): "cancelamento",
"cancelar" e "cancelado" casam entre si.

## Embeddings e reordenador

O padrão são **modelos locais de verdade**, que entendem significado em português e em
inglês, rodando na CPU em Rust puro (tract + tokenizers), sem DLL do ONNX Runtime e sem
rede depois de baixados:

| Modelo | Para quê | Tamanho | Licença |
| --- | --- | --- | --- |
| `multilingual-e5-large` (int8, 1024 dimensões) | vetores (padrão) | 562 MB | MIT |
| `jina-reranker-v2-base-multilingual` (int8) | reordenador (padrão) | 280 MB | CC-BY-NC-4.0 (uso não comercial) |
| `multilingual-e5-small` (int8, 384 dimensões) | vetores, modo leve (`ZYLOS_MODELO_EMBEDDINGS=e5-small`) | 118 MB | MIT |

Os vetores ficam no próprio SQLite do índice, na extensão `sqlite-vec`.

```bash
zylos modelos baixar   # baixa para ~/.zylos/modelos, conferindo o SHA-256 de cada arquivo
zylos modelos estado   # mostra o que está instalado e o que o gateway vai usar
```

O gateway também baixa os modelos em segundo plano na primeira subida (desligue com
`ZYLOS_MODELOS_BAIXAR=0`); eles passam a valer na subida seguinte. Até lá, e em máquinas
sem o modelo, vale o *hashing* local.

**Custo.** Indexar com o e5-large leva cerca de 0,5 s por pedaço num runner de 4 núcleos
(um manual de 100 páginas, uns 2 a 3 minutos), e só uma vez: depois só o que mudou. Cada
busca leva ~0,1 s nos vetores e alguns segundos no reordenador (20 pares, ~0,4 s por par
num núcleo, divididos entre os núcleos). Para buscas mais rápidas, `ZYLOS_REORDENADOR=nenhum`
(77% no top 5 em vez de 88%) ou o modo leve com o e5-small (72%).

| Variável | O que faz |
| --- | --- |
| `ZYLOS_EMBEDDINGS` | `local` (o modelo, baixando no primeiro uso), `hash` (sem modelo) ou `auto` (padrão: o modelo se já estiver baixado, senão hash). |
| `ZYLOS_MODELO_EMBEDDINGS` | `e5-large` (padrão) ou `e5-small` (leve). Trocar reindexa as coleções sozinho. |
| `ZYLOS_REORDENADOR` | `nenhum` desliga o reordenador; sem a variável, ele vale quando está baixado. |
| `ZYLOS_MODELOS_DIR` | Pasta dos modelos (padrão `~/.zylos/modelos`). |
| `ZYLOS_MODELOS_URL` | Espelho no lugar do Hugging Face, com uma pasta por modelo (`<url>/multilingual-e5-large/onnx/model_quantized.onnx`, `<url>/jina-reranker-v2-base-multilingual/tokenizer.json`...); o SHA-256 é conferido do mesmo jeito. |
| `ZYLOS_MODELOS_BAIXAR` | `0` impede o gateway de baixar os modelos sozinho. |
| `ZYLOS_EMBEDDINGS_URL` | Base de um serviço no formato OpenAI (`.../v1`), como OpenAI, Ollama, LM Studio ou vLLM. |
| `ZYLOS_EMBEDDINGS_MODELO` | O modelo, por exemplo `text-embedding-3-small` ou `nomic-embed-text`. |
| `ZYLOS_EMBEDDINGS_CHAVE` | A chave, quando o serviço pede. |
| `ZYLOS_DOCUMENTOS_DIR` | Onde fica o índice (padrão `~/.zylos/documentos`). |
| `ZYLOS_MEMORIA_SIMILARIDADE` | Similaridade mínima para a memória achar por significado (padrão: a do modelo, 0,80 no e5 e 0,45 no hashing). |

Com `URL` e `MODELO`, os vetores vêm do serviço remoto. O *hashing* (`ZYLOS_EMBEDDINGS=hash`)
funciona sem rede e sem modelo, acha variações da mesma palavra ("contrato", "contratual"),
mas não sinônimos.

Cada coleção guarda o modelo com que foi indexada. Se o modelo mudar (por exemplo, depois
de baixar o local), a coleção é reindexada sozinha no próximo documento adicionado;
`POST .../reindexar` faz isso na hora. Mudar um documento só recalcula os pedaços cujo
texto mudou. Um índice antigo (antes do `sqlite-vec`) é migrado ao abrir, sem recalcular
os vetores.

## Para os bots

Ative a família `memoria` no `[ferramentas]` do bot:

- `documentos.importar {caminho, colecao}`: indexa um arquivo ou uma pasta do espaço de trabalho.
- `documentos.buscar {consulta, colecao, limite}`: devolve os trechos, com documento, seção e
  página. No chat do cockpit, a resposta mostra essas **fontes** (abrem o trecho) e a
  conversa guarda a lista `Fontes: [1] manual.pdf › Garantia · p. 3`.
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
curl -X POST localhost:3000/api/v1/crawl -d '{"url": "https://docs.exemplo.com/", "profundidade": 3}'
curl -X POST localhost:3000/api/v1/documentos/colecoes/produto/importar-rastreio -d '{"crawl_id": "..."}'
curl -X POST localhost:3000/api/v1/documentos/colecoes/produto/buscar -d '{"consulta": "como cancelar a assinatura"}'
```

No cockpit, a aba **Documentos** faz o mesmo: escolher a coleção, colar um documento,
importar um rastreamento, reindexar e buscar.

## Qualidade

`evals/rag/` tem 200 perguntas escritas à mão sobre 25 documentos do próprio zylos
(congelados em `evals/rag/corpus/`), quase todas com outras palavras que não as do texto,
cada uma com o trecho exato que responde. Acerto = o trecho está num dos 5 primeiros
pedaços. `cargo test --release -p zylos-rag --test avaliacao` mede acerto@1, acerto@5, MRR@10
e o tempo por consulta; o resultado está em [`evals/rag/RESULTADO.md`](../evals/rag/RESULTADO.md).
O job `rag-modelo` do CI baixa os modelos (com cache), roda a avaliação a cada PR e falha
abaixo de 85% no top 5.

Medido no CI (top 5, 200 perguntas):

| Configuração | top 5 |
| --- | --- |
| hashing (sem modelo) | 54,5% |
| e5-small | 72% |
| e5-large | 77% |
| e5-small + reordenador | 82% |
| **e5-large + reordenador (padrão)** | **88%** |

`crates/zylos-rag/tests/busca.rs` cobre o resto: migração do índice antigo, reindexação
parcial, página no PDF e a busca na pasta `docs/`.
