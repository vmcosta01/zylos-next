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

- Texto, Markdown, reStructuredText, HTML e PDF. O PDF é lido pelo próprio zylos, sem programa
  instalado; o escaneado precisa do `tesseract`.
- Word, Excel e PowerPoint (`.docx`, `.xlsx`, `.xlsm`, `.pptx`), CSV e TSV.
- Os formatos antigos e os do LibreOffice (`.doc`, `.rtf`, `.odt`, `.xls`, `.xlsb`, `.ods`, `.ppt`),
  que o zylos converte antes de ler. Arquivo com senha, estragado ou do Excel 95 dá o motivo.
- Photoshop e InDesign (`.psd`, `.psb`, `.indd`, `.idml`): entram os textos e os nomes das camadas.

Os documentos são partidos em pedaços de até 800 caracteres (~270 tokens do e5) com 120 de
sobreposição, seguindo a estrutura: títulos de Markdown (um `# comentário` dentro de bloco
de código não conta), parágrafos e páginas de PDF. Cada pedaço sabe a seção (`Instalação >
Docker`) e a página de onde veio, para a citação.

O jeito de cortar pode mudar: veja [Como os documentos são cortados](#como-os-documentos-são-cortados).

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
(os 634 pedaços da avaliação, 294 s), e só uma vez: depois só o que mudou. Cada busca leva
~2,5 s no mesmo runner, quase tudo no reordenador (20 pares, ~0,4 s por par num núcleo,
divididos entre os núcleos). Para buscas mais rápidas, `ZYLOS_REORDENADOR=nenhum`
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
| `ZYLOS_RAG_ENXUGAR` | `1` manda ao modelo só as frases dos trechos que respondem à pergunta; um número entre 0,1 e 0,9 diz quanto do texto fica (padrão: desligado). |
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
- `documentos.buscar {consulta, colecao, limite, enxugar}`: devolve os trechos, com documento, seção e
  página, cada um com uma marca (`[c-1a2b3c]`) que o bot põe no fim da frase que saiu dele. A
  resposta é conferida com o trecho antes de sair e termina com a lista "De onde veio". As regras,
  as mesmas da busca do segundo cérebro, estão em
  [rb-paginas-do-cerebro](../runbooks/rb-paginas-do-cerebro.md).
  Com `enxugar`, o modelo recebe só as frases que respondem, em cerca de metade do tamanho, e
  a fonte continua com o trecho inteiro. Compensa com muitos trechos: com 10, a resposta se
  perde em 1 de cada 100 perguntas; com 5, em 4 (`docs/benchmarks/texto-enxugado.md`).
- `memoria.buscar` passa a achar também por significado o que o bot guardou com `memoria.lembrar`.
  A lembrança também vem com marca: citá-la não é obrigatório, mas a citação é conferida.

## API

| Rota | O que faz |
| --- | --- |
| `GET /api/v1/documentos/colecoes` | Coleções, com modelo e totais. |
| `GET /api/v1/documentos/colecoes/:col` | Documentos da coleção. |
| `DELETE /api/v1/documentos/colecoes/:col` | Apaga a coleção. |
| `POST /api/v1/documentos/colecoes/:col/documentos` | `{nome, texto}` ou `{nome, base64}`; o formato vem do nome. Texto igual não reindexa. |
| `DELETE /api/v1/documentos/colecoes/:col/documentos?nome=...` | Tira um documento. |
| `POST /api/v1/documentos/colecoes/:col/buscar` | `{consulta, limite}`. |
| `GET /api/v1/documentos/colecoes/:col/pedacos?nome=...` | Como um documento foi cortado: texto, seção, tokens, contexto e quantos caracteres repetem o pedaço anterior. |
| `POST /api/v1/documentos/colecoes/:col/reindexar` | Corta de novo os documentos feitos com outra receita; se não há nenhum, refaz os vetores. |
| `POST /api/v1/documentos/colecoes/:col/importar-rastreio` | `{crawl_id}`: indexa as páginas de um rastreamento, uma por URL. |

Exemplo: rastrear a documentação de um produto e perguntar a ela.

```bash
curl -X POST localhost:3000/api/v1/crawl -d '{"url": "https://docs.exemplo.com/", "profundidade": 3}'
curl -X POST localhost:3000/api/v1/documentos/colecoes/produto/importar-rastreio -d '{"crawl_id": "..."}'
curl -X POST localhost:3000/api/v1/documentos/colecoes/produto/buscar -d '{"consulta": "como cancelar a assinatura"}'
```

No cockpit, a aba **Documentos** faz o mesmo: escolher a coleção, colar um documento,
importar um rastreamento, reindexar e buscar. Clicar no nome de um documento mostra os
pedaços dele, uma cor para cada um.

## Figuras, tabelas e equações

Em DOCX, PDF e HTML, cada tabela, figura e equação vira um trecho próprio, com a legenda, a
seção e a página. A citação diz o que é: `contas.pdf › Receitas · p. 2 · tabela`.

| O que | Word | PDF |
| --- | --- | --- |
| Tabela | Sim | Sim, pela posição do texto na página |
| Figura | Legenda, texto alternativo e o texto escrito na imagem | Legenda e o texto escrito na imagem |
| Gráfico e diagrama do Word | Os números e os textos, lidos do próprio arquivo | Como figura, se for imagem; senão, só a legenda |
| Equação | Em LaTeX | Não: fica como o PDF a escreve, no meio do texto |

De páginas HTML saem só as tabelas e as legendas. PowerPoint continua só com o texto.

O texto escrito na imagem vem do `tesseract`, no próprio computador; sem ele instalado, ficam a
legenda e o texto alternativo.

### Página escaneada

Cada página do PDF decide por si: a que é digitalização ou foto vai inteira para o `tesseract`, mesmo com o
carimbo do tribunal por cima. Se a leitura sai incerta, o zylos clareia, limpa e endireita a imagem e lê de
novo. O texto entra marcado com `[texto via OCR]`; se ainda restou dúvida, também com
`[leitura incerta: confira os valores no original]`. Instale o `tesseract` com o português. A leitura de
autos e de contratos usa o mesmo caminho e marca a página como "lida da imagem".

Para a página que continua incerta, um modelo pequeno pode ler no próprio computador. Nasce desligado:

1. Ponha numa pasta o `llama-mtmd-cli` do [llama.cpp](https://github.com/ggml-org/llama.cpp/releases) e os
   dois arquivos do [GLM-OCR](https://huggingface.co/ggml-org/GLM-OCR-GGUF) (`GLM-OCR-Q8_0.gguf` e
   `mmproj-GLM-OCR-Q8_0.gguf`, 1,4 GB).
2. Aponte a pasta em `ZYLOS_OCR_MODELO`.

A página que ele lê continua com o aviso de conferir: o modelo também troca um número de vez em quando.

Ele usa só o processador, abre para uma página e fecha em seguida. Ocupa uns 3 GB de memória, e só abre se
sobrarem 4 GB para o resto do computador. Na nuvem, com 4 núcleos, levou de um minuto e meio a dois por
página; uma planilha fotografada com sombra passou de 30 para 52 números certos, de 52. A importação tem 10
minutos, então um documento com muitas páginas ruins fica com a leitura comum nas últimas.

Para um bot também descrever as figuras, ponha o nome dele em `ZYLOS_RAG_FIGURAS_BOT`. O modelo
dele precisa enxergar imagens. **As imagens do documento vão para o provedor desse bot**, até 20 por
documento e US$ 0,05, sem a máscara que os textos sigilosos ganham. Sem a variável nada sai do computador.

Documento importado antes desta versão continua como estava: importe o arquivo de novo.

## Como os documentos são cortados

A receita do corte é um texto curto em `ZYLOS_RAG_CORTE`: a unidade, o tamanho máximo e a
sobreposição, e depois o que mais ligar, separado por `;`. Sem a variável vale
`caracteres:800/120`.

```bash
ZYLOS_RAG_CORTE="tokens:270/40;tabelas;codigo"
```

| Parte | O que faz |
| --- | --- |
| `caracteres:800/120` | Pedaços de até 800 caracteres, repetindo até 120 do anterior. |
| `tokens:270/40` | O mesmo em tokens do modelo de busca (de 32 a 480), só em frases inteiras. |
| `frases=2` | O fim de uma seção não fica com menos de 2 frases sozinhas. |
| `tabelas` | Tabela dividida repete a legenda e o cabeçalho em cada pedaço (Markdown, HTML, planilha). |
| `codigo` | Código (Rust, Python, TypeScript, JavaScript, Go) cortado por função e classe; o pedaço do meio começa com a assinatura de onde saiu. |
| `vizinho=ambos:40` | Cada pedaço é achado também pelo fim do anterior e pelo começo do próximo (`antes`, `depois` ou `ambos`, até 40 da unidade). O texto mostrado não muda. |
| `semantico` | Fecha o pedaço onde o assunto muda, comparando os vetores das frases. Indexar custa um vetor a mais por frase. |
| `tardio` | O vetor de cada pedaço sai da leitura da seção inteira (*late chunking*). Só com o modelo local. |
| `modelo` | Um modelo de linguagem diz onde o assunto muda. **O texto vai para o provedor do bot** de `ZYLOS_RAG_CORTE_BOT`, com teto de US$ 0,05 por documento. |

Nas 200 perguntas de avaliação nenhum destes cortes venceu o padrão com o reordenador ligado;
os números estão em [`evals/rag/CORTES.md`](../evals/rag/CORTES.md).

Frase maior que o tamanho é cortada em pausas e palavras; nada passa do limite.
`ZYLOS_RAG_REGRAS` aponta um TOML com outras abreviações e delimitadores (o padrão, em
português, é `crates/zylos-rag/src/regras_pt_br.toml`).

Cada documento guarda a receita com que foi cortado e o texto original (comprimido). Depois
de trocar a receita, os antigos continuam na busca e o zylos avisa no log e na tela; refazer é
com você, porque custa vetores. Documento indexado antes desta versão não tem o original
guardado: importe o arquivo de novo.

```bash
zylos-cli rag pedacos manual.pdf                       # como o arquivo seria cortado
zylos-cli rag pedacos manual.pdf --corte "tokens:200/30;tabelas" --ver pedacos.html
zylos-cli rag colecoes                                 # quem está com corte antigo
zylos-cli rag reindexar contratos                      # corta de novo
```

`--corte` com `modelo` também usa o bot de `ZYLOS_RAG_CORTE_BOT`; sem ele, o comando avisa que
ignorou o `modelo`.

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
| hashing (sem modelo) | 53,5% |
| e5-small | 72% |
| e5-large | 77% |
| e5-small + reordenador | 82% |
| **e5-large + reordenador (padrão)** | **88%** |

`crates/zylos-rag/tests/busca.rs` cobre o resto: migração do índice antigo, reindexação
parcial, página no PDF e a busca na pasta `docs/`.

`evals/rag-figuras/` tem outras 40 perguntas, sobre 8 documentos inventados, em que a resposta
está numa tabela, figura ou equação. A meta é 80% no top 5 com os modelos locais; roda no mesmo
job do CI.
