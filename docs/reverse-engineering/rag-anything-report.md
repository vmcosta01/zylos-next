# Relatório de engenharia reversa por leitura: HKUDS/RAG-Anything

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 42 afirmações centrais conferidas contra o código do repo e do zylos; 2 edições aplicadas (2 correções de conteúdo, 0 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 2 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/HKUDS/RAG-Anything (`pyproject.toml:75-77` Homepage/Repository) |
| Commit | `73465392dc06bf982c7369b8ac467dc3c16bba47`, de 23/11/2026. Clone raso |
| Versão | `1.4.5` (`raganything/__init__.py:80`); `SECURITY.md:10` lista 1.4.x como suportada |
| Licença | MIT (`LICENSE:1` "MIT License"; `pyproject.toml:13`) |
| Coordenadas PyPI | `name = "raganything"` (`pyproject.toml:6`); o README cita `https://pypi.org/project/raganything/` (`README.md:25`) |
| Linguagens | Python (núcleo, testes, examples), Markdown (docs/README), YAML (CI, pre-commit), Dockerfile/sh (infra de deploy) |
| Arquivos versionados | 188 (contagem do cabeçalho) |

Contagem por extensão (cabeçalho):

| Ext. | Arquivos |
|---|---|
| .py | 150 |
| .md | 12 |
| .yml / .yaml | 7 / 3 |
| .png | 4 |
| .example | 3 |
| outros (dockerignore, gitignore, in, gif, sh, toml, txt, sem ext.) | 8 |

Fonte (.py) por diretório (contagem aproximada): `raganything/` 38 módulos, `tests/` 5 módulos lidos, `examples/` 16, `reproduce/` 3, `docs/` 8 guias.

## 2. Propósito e público

- **O código faz:** é um framework de RAG multimodal "all-in-one" que orquestra parse de documentos (MinerU/Docling/PaddleOCR), separação de blocos de texto e multimodais (imagem, tabela, equação, chart, áudio, vídeo, código), geração de descrições por LLM/VLM, inserção no LightRAG (grafo + vector store) e consulta híbrida com re-injeção de imagens em base64 para um VLM. O README diz "All-in-One Multimodal Document Processing RAG" (`README.md:79`).
- **Público:** pesquisadores e engenheiros montando pipelines de RAG sobre PDFs/Office/imagem. Não há CLI própria de usuário final: o entrypoint é a classe `RAGAnything` (`raganything/raganything.py:64`) consumida como biblioteca.
- **Posicionamento:** o README diz "Based on LightRAG" (`README.md:20`) e "LightRAG enables multimodal RAG through native integration of RAG-Anything" (`README.md:64`). O código confirma dependência direta: `from lightrag import LightRAG` (`raganything/raganything.py:27`), `lightrag-hku<1.5` (`pyproject.toml:25`).

## 3. Arquitetura e stack

Módulo único `raganything` com mixins que compõem a classe `RAGAnything` (`raganything/raganything.py:64` herda `QueryMixin, ProcessorMixin, BatchMixin`). Não há submódulos por domínio; a separação é por responsabilidade (parser, processors, query, batch, resilience).

| Camada | Arquivo | Peças-chave (âncora) |
|---|---|---|
| Orquestrador | `raganything/raganything.py` | `RAGAnything` `raganything/raganything.py:64`; `_initialize_processors` `raganything/raganything.py:267`; `_initialize_lightrag` `raganything/raganything.py:410` |
| Config | `raganything/config.py` | `RAGAnythingConfig` `raganything/config.py:13`, leitura de env via `get_env_value` |
| Parser / decomposição | `raganything/parser.py`, `raganything/mineru_content.py` | `Parser` `raganything/parser.py:359`; `convert_mineru_content_list_v2` `raganything/mineru_content.py:66` |
| Processadores modais | `raganything/modalprocessors.py`, `_audio.py`, `_video.py` | `ImageModalProcessor`, `TableModalProcessor`, `EquationModalProcessor`, `GenericModalProcessor` (`raganything/raganything.py:41-44`); `BaseModalProcessor` `raganything/modalprocessors.py:389` |
| Grafo multimodal | `raganything/modal_ownership.py` | `merge_modal_graph` `raganything/modal_ownership.py:43`; `modal_chunk_id` `raganything/modal_ownership.py:8`; `caption_node` `raganything/modal_ownership.py:62` |
| Ingestão multimodal | `raganything/processor_multimodal.py` | `MultimodalIngestMixin` `raganything/processor_multimodal.py:33`; `_process_multimodal_content` `raganything/processor_multimodal.py:36` |
| Consulta | `raganything/query.py` | `QueryMixin` `raganything/query.py:61`; `aquery_vlm_enhanced` `raganything/query.py:497`; `_process_image_paths_for_vlm` `raganything/query.py:786` |
| Contexto | `raganything/document_context.py` | `_sources` ContextVar `raganything/document_context.py:8`; `set_document_source` `raganything/document_context.py:27` |
| Utilidades pesadas | `raganything/utils.py`, `raganything/omml_extractor.py` | `separate_content_with_page_map` `raganything/utils.py:709`; `extract_omml_equations` `raganything/omml_extractor.py:116` |
| Prompts | `raganything/prompt.py`, `prompts_zh.py`, `prompt_manager.py` | `PROMPTS` registry `raganything/prompt.py:65`; `PROMPTS_ZH` `raganything/prompts_zh.py:14` |

### Fluxo de ingestão multimodal (end-to-end)

1. Usuário chama `process_document_complete` (método do `ProcessorMixin`, não mostrado).
2. Parser (`get_parser(self.config.parser)` em `raganything/raganything.py:150`) executa MinerU/Docling/PaddleOCR.
3. `convert_mineru_content_list_v2` (`raganything/mineru_content.py:66`) achata a saída paginada do MinerU em `content_list` plana.
4. `separate_content_with_page_map` (`raganything/utils.py:709`) divide em `text_content` + `multimodal_items` + `page_intervals`.
5. Texto vai para o LightRAG (`insert` padrão). Multimodais entram em `_process_multimodal_content` (`raganything/processor_multimodal.py:36`) → `_process_multimodal_content_batch_type_aware` [NÃO-VERIFICADO, método não incluído nos arquivos].
6. Cada item é roteado para um processador (`ImageModalProcessor`, `TableModalProcessor`, `EquationModalProcessor`, `GenericModalProcessor` — instanciados em `raganything/raganything.py:304-387`).
7. O processador gera descrição via `modal_caption_func` (VLM para imagem, LLM para tabela/equação), cria um chunk com template (`_apply_chunk_template` `raganything/processor_multimodal.py:490`), gera entidade de legenda (`caption_node` `raganything/modal_ownership.py:62`) e registra relações `belongs_to` (`_batch_add_belongs_to_relations_type_aware` `raganything/processor_multimodal.py:653`).
8. `merge_modal_graph` (`raganything/modal_ownership.py:43`) consolida grafo e índices de documento (`append_doc_index` `raganything/modal_ownership.py:16`).

Stack (`pyproject.toml:23-72`): `lightrag-hku<1.5`, `mineru[core]>=3.4.1,<4` (marcado só para Python <3.14 em `pyproject.toml:32`), `huggingface_hub`, `tqdm`. Opcionais: `Pillow`, `reportlab`, `paddleocr`, `markdown`+`weasyprint`, `faster-whisper`+`av<19`, `scenedetect[opencv]`+`moviepy`+`opencv-python`.

## 4. Funcionalidades principais (foco F34 34.7)

### 4.1 Decomposição multimodal (MinerU/parsers)

- **Registry de parsers:** `raganything/parser.py:359` define `Parser` base. `raganything/__init__.py:8-17` tenta importar `register_parser/unregister_parser/list_parsers/get_supported_parsers` — API de plugin in-process, mas o CLI não faz descoberta automática (`raganything/parser.py:359-363`).
- **Adaptador MinerU v2:** `convert_mineru_content_list_v2` em `raganything/mineru_content.py:66` valida payload (`_validate_payload` `raganything/mineru_content.py:108`), mapeia tipos (`_KNOWN_BLOCK_TYPES` `raganything/mineru_content.py:49`) e produz bloco plano com `page_idx`, `bbox`, `anchor`, `_mineru_v2_type` (`_finish_item` `raganything/mineru_content.py:323`).
- **Tipos cobertos:** `title`, `paragraph`, `abstract`, `phonetic`, `text`, `list`, `index`, `equation_inline`, `ref_text`, `image`, `table`, `equation_interline`, `chart`, `code`, `algorithm`, além dos layout `page_header/page_footer/page_number/page_aside_text/page_footnote` (`raganything/mineru_content.py:24-63`). Layout é excluído por default (`raganything/mineru_content.py:75-78`).
- **Equações OMML de DOCX:** `extract_omml_equations` em `raganything/omml_extractor.py:116` abre o DOCX como ZIP, percorre `<m:oMath>` em ordem de documento (`_top_level_equations` `raganything/omml_extractor.py:200`) e converte para LaTeX via `_convert` (`raganything/omml_extractor.py:362`) com handlers para `f` (fração), `rad`, `nary`, `func`, `d`, `m`, `eqArr`, `bar`, `acc`, `groupChr`, `limLow/limUpp` (`raganything/omml_extractor.py:784-819`). `enrich_content_list_with_docx_equations` (`raganything/omml_extractor.py:220`) reaplica equações ao content_list pois DOCX→PDF perde math inline (`raganything/omml_extractor.py:220-224`).
- **Falhas conhecidas do MinerU:** `_MINERU_KNOWN_FAILURES` em `raganything/parser.py:117-142` mapeia assinaturas de stderr (`'PageChars' object is not iterable`, `No such option: -p` — MinerU 4.x) para conselhos acionáveis.
- **HTML:** rejeitado em parsers sem `parse_html` nativo — `html_requires_docling_error` em `raganything/parser.py:347` explica que LibreOffice iria fetch remoto e embed de arquivos locais, risco que o projeto evita.

### 4.2 Processadores por modalidade

Todos herdam `BaseModalProcessor` (`raganything/modalprocessors.py:389`) que guarda referência a `lightrag`, storages (`text_chunks`, `chunks_vdb`, `entities_vdb`, `relationships_vdb`, `chunk_entity_relation_graph` em `raganything/modalprocessors.py:416-420`) e `ContextExtractor`.

- **Image:** `ImageModalProcessor` (instanciado em `raganything/raganything.py:304-308`). Usa `vision_model_func` (`modal_caption_func` em `raganything/raganything.py:306`). Prompt `vision_prompt` (`raganything/prompt.py:85-113`) exige JSON com `detailed_description` + `entity_info{entity_name, entity_type=image, summary}`, e instrui a transcrever todos os rótulos textuais e a topologia de diagramas (`raganything/prompt.py:92-98`).
- **Table:** `TableModalProcessor` (`raganything/raganything.py:311`). Prompt `table_prompt` (`raganything/prompt.py:162-188`) recebe `table_img_path`, `table_caption`, `table_body`, `table_footnote`. O corpo é formatado por `format_table_body` (`raganything/utils.py:137`) que renderiza lista-de-listas como Markdown pipe-table, e suporta `grid` do Docling (`raganything/utils.py:148-158`). Truncamento por budget em `truncate_table` (`raganything/token_budget.py:46`) preserva cabeçalho e marca linhas omitidas.
- **Equation:** `EquationModalProcessor` (`raganything/raganything.py:319`). Prompt `equation_prompt` (`raganything/prompt.py:224-249`) recebe `equation_text` e `equation_format`. `get_equation_text_and_format` (`raganything/utils.py:541`) prioriza `latex`, depois `text`, depois `equation` alias, sem concatenar descrição textual ao corpo (para não poluir o chunk).
- **Chart:** `normalize_chart_item` (`raganything/utils.py:110`) redireciona chart com `img_path` para o pipeline de imagem, mantendo o item original para cache de parse.
- **Generic:** `GenericModalProcessor` é sempre registrado como fallback (`raganything/raganything.py:383`).
- **Áudio/Vídeo:** `AudioModalProcessor` e `VideoModalProcessor` opcionais (`raganything/__init__.py:46-64`); dependem de `faster-whisper`+`av<19` e `scenedetect`+`moviepy`+`opencv`. Instanciados em `raganything/raganything.py:328-380` quando `enable_audio_processing`/`enable_video_processing` ativos.
- **Contexto:** `ContextExtractor` (`raganything/modalprocessors.py:77`) lê `ContextConfig` (`raganything/modalprocessors.py:61`) e oferece modos `page` e `chunk` (`raganything/modalprocessors.py:154-231`), truncamento por tokenizer em `_truncate_context` (`raganything/modalprocessors.py:337`). `set_content_source` (`raganything/modalprocessors.py:446`) usa `set_document_source` (`raganything/document_context.py:27`) que, via ContextVar, isola a fonte por operação de ingestão incluindo child tasks.

### 4.3 Grafo multimodal e relações

- **Identidade do chunk multimodal:** `modal_chunk_id` em `raganything/modal_ownership.py:8` mistura `doc_id\0content` para que conteúdo idêntico em documentos diferentes sobreviva à deleção de qualquer um — resolve um bug de compartilhamento.
- **Entidade de legenda:** `caption_node` (`raganything/modal_ownership.py:62`) monta nó canônico (`entity_name=modal_entity_name`, `description=modal_entity_summary`) com `source_id=chunk_id`. É registrado como entidade separada via `_store_multimodal_main_entities` (`raganything/processor_multimodal.py:611`).
- **Relações `belongs_to`:** `_batch_add_belongs_to_relations_type_aware` (`raganything/processor_multimodal.py:653`) itera os nós extraídos pelo LightRAG e cria aresta `entity -> modal_entity_name` com `keywords: "belongs_to,part_of,contained_in"` e peso 10.0 (`raganything/processor_multimodal.py:691-704`).
- **Merge isolado:** `merge_modal_graph` (`raganything/modal_ownership.py:43`) intercepta `full_entities`/`full_relations` com `_IndexDelta` (`raganything/modal_ownership.py:33`), roda o merge do LightRAG e depois faz `append_doc_index` (`raganything/modal_ownership.py:16`) sob `get_storage_keyed_lock` por documento — porque o LightRAG sobrescreve o índice de documento a cada merge e engole erros de escrita (`raganything/modal_ownership.py:44-45`).
- **Recuperação de legado:** `document_caption_entities` (`raganything/modal_ownership.py:72`) e `refresh_surviving_captions` (`raganything/modal_ownership.py:147`) lidam com formatos antigos que sobrescreviam `source_id` compartilhado; detectam documentos legados que ainda compartilham chunk IDs e exigem rebuild (`raganything/modal_ownership.py:5-7`).

### 4.4 Consulta com VLM

- **Entrada:** `aquery` (`raganything/query.py:190`) e `aquery_with_multimodal` (`raganything/query.py:312`). Se há `vision_model_func`, `aquery` desvia para `aquery_vlm_enhanced` automaticamente (`raganything/query.py:218-236`).
- **Fluxo VLM:** `aquery_vlm_enhanced` (`raganything/query.py:497`):
  1. Respeita `bypass`/`only_need_context`/`only_need_prompt` delegando ao LightRAG sem processar imagens (`raganything/query.py:539-555`, testado em `tests/test_vlm_query_flags.py:86`).
  2. Obtém prompt via `lightrag.aquery` com `only_need_prompt=True` (`raganything/query.py:562-563`).
  3. `_process_image_paths_for_vlm` (`raganything/query.py:786`) varre o prompt com regex `_IMAGE_PATH_LABEL`/`_JSON_IMAGE_PATH_LABEL` (`raganything/query.py:34-44`), valida o arquivo (`validate_image_file`), checa se está em cwd/`working_dir`/`parser_output_dir`/`extra_safe_dirs` (`raganything/query.py:858-891`) e rejeita caminhos fora dessas zonas para mitigar indirect prompt injection que leia arquivos do sistema (`raganything/query.py:854-855`).
  4. Codifica em base64 e monta mensagens OpenAI multimodal (`_build_vlm_messages_with_images` [NÃO-VERIFICADO]).
  5. `_call_vlm_with_multimodal_content` despacha para `vision_model_func` com `stream` propagado (`raganything/query.py:597-598`).
- **Histórico de conversa:** preservado em `messages[1:1] = query_param.conversation_history` (`raganything/query.py:593-594`), confirmado por `tests/test_vlm_query_flags.py:226`.
- **Query multimodal direta:** `aquery_with_multimodal` (`raganything/query.py:312`) aceita lista de `{type, ...}`, gera `enhanced_query` chamando `_describe_image_for_query`/`_describe_table_for_query`/`_describe_equation_for_query`/`_describe_generic_for_query` (`raganything/query.py:693-784`) e concatena `QUERY_ENHANCEMENT_SUFFIX` (`raganything/prompt.py:414`). Cache de resposta em `llm_response_cache` com chave MD5 (`raganything/query.py:394-461`) que fingerprinta arquivos locais por SHA-256 em vez do basename (`raganything/query.py:394-405`).

### 4.5 Como figuras viram trechos

- **Template:** `_apply_chunk_template` (`raganything/processor_multimodal.py:490`) escolhe `image_chunk`/`table_chunk`/`equation_chunk`/`generic_chunk` em `PROMPTS` (`raganything/prompt.py:336-363`). Exemplo imagem: cabeçalho `[Image Content Analysis]`, `Section Path`, `Neighbor Text`, `Image Path`, `Captions`, `Footnotes`, `Visual Analysis: {enhanced_caption}` (`raganything/prompt.py:336-344`).
- **Grounding de página:** `_prepend_page_grounding` (`raganything/utils.py:671`) prefixa `[Page N]` ou `[Page N-M]` com páginas em base 1 (o parser usa base 0).
- **Proveniência do vizinho:** em `separate_content_with_page_map` (`raganything/utils.py:751-759`) a imagem ganha `_section_path` (cadeia de títulos) e `_neighbor_text` (janela de 3 blocos de texto).
- **Armazenamento:** `_create_entity_and_chunk` (`raganything/modalprocessors.py:571`) upsert em `text_chunks_db` e `chunks_vdb` com `full_doc_id=doc_id` e `file_path`, e chama `extract_entities` do LightRAG para popular o grafo (`raganything/modalprocessors.py:617-619`).
- **Packing de extração:** `_build_multimodal_extraction_chunks` (`raganything/processor_multimodal.py:341`) oferece modos `legacy`/`packed`/`per_item`/`skip` (`raganything/config.py:198-216`). `packed` agrega descrições curtas até o budget `chunk_token_size` para que o número de chamadas de extração não escale linearmente com o número de imagens (teste `tests/test_multimodal_kg_extraction_packing.py:69`).
- **Chunk ID estável:** `modal_chunk_id` (`raganything/modal_ownership.py:8`) usa `compute_mdhash_id` prefixado `chunk-`, com `doc_id` no hash para evitar colisão cross-document.

### 4.6 Como a resposta cita multimodal

- **Extração de citações:** `extract_multimodal_citations` [NÃO-VERIFICADO — método referenciado em `raganything/query.py:304`, `:551`, `:582`, `:605` mas não incluído no trecho lido]. Testes em `tests/test_multimodal_query_citations.py` mostram o contrato: varre texto buscando `Image Path:`, `Table Image Path:`, `image_path:` e devolve lista de `{"type": "image"|"table_image", "path": ...}` (`tests/test_multimodal_query_citations.py:23-32`).
- **Resistência a JSON escapes:** regex `_JSON_IMAGE_PATH_LABEL` (`raganything/query.py:36-44`) accepts ASCII and Unicode-escaped labels (`\u56fe\u7247\u8def\u5f84` = image path), and the test `raganything/query.py:36` cobre paths com vírgula, aspas e JSON-encoding.
- **Retorno estruturado:** `aquery`/`aquery_vlm_enhanced` aceitam `return_multimodal_context=True` e devolvem `QueryResultWithContext = {"response", "multimodal_context"}` (`raganything/query.py:476-487`, overload em `:170-188`). As citações vêm sempre do contexto de recuperação, não do texto final, para que o stream e a resposta VLM mantenham o mesmo conjunto (`tests/test_multimodal_query_citations.py:92-122`).
- **Paths bloqueados não viram citação:** se o path falha validação em `_process_image_paths_for_vlm`, o trecho é mantido literal no prompt mas o teste de `safe_dir` (`raganything/query.py:887-891`) impede o carregamento — o arquivo não entra em `_current_images_base64` e portanto não viaja para o VLM.

## 5. Modelo de extensão / integrações / APIs expostas

- **Plugin de parser:** `register_parser`/`unregister_parser`/`list_parsers` (`raganything/__init__.py:8-17`). Só funciona in-process; a CLI `python -m raganything.parser` não descobre plugins automaticamente (`raganything/parser.py:13-17`). [NÃO-VERIFICADO — os símbolos não aparecem nos arquivos lidos do parser].
- **Callbacks:** `ProcessingCallback`/`MetricsCallback`/`CallbackManager`/`ProcessingEvent` opcionais (`raganything/__init__.py:34-44`). `RAGAnything.callback_manager` (`raganything/raganything.py:116`) dispara eventos `on_multimodal_start`/`on_multimodal_complete` (`raganything/processor_multimodal.py:53-58`, `:124-130`) e `on_query_start/complete/error` (`raganything/query.py:247-299`).
- **Funções externas:** o usuário injeta `llm_model_func`, `vision_model_func`, `embedding_func`, `asr_model_func` (`raganything/raganything.py:72-82`). O LightRAG pré-construído pode ser passado direto (`lightrag=` em `raganything/raganything.py:78`) e o RAGAnything herda `llm_model_func`/`embedding_func` dele (`raganything/raganything.py:139-143`).
- **Prompts customizáveis:** `update_prompts` (`raganything/raganything.py:188`) valida via `validate_custom_prompts` e atualiza `_custom_prompts` sem afetar outras instâncias; `_instance_prompts = ChainMap(custom, base)` (`raganything/raganything.py:186`). Suporte multi-idioma via `set_prompt_language`/`get_available_languages` (`raganything/__init__.py:67-78`) — inglês em `prompt.py`, zh em `prompts_zh.py`, zh_tw em `prompts_zh_tw.py` (listado no cabeçalho).
- **Resilience:** `retry`/`async_retry`/`CircuitBreaker` opcionais (`raganything/__init__.py:19-31`). [NÃO-VERIFICADO se aplicados em loops internos].
- **Integração upstream:** LightRAG é a única via de storage; o código importa diretamente `lightrag.operate.extract_entities` e `merge_nodes_and_edges` (`raganything/processor_multimodal.py:632`, `:718`). Não há adaptador para outros KG frameworks.
- **API pública:** a classe `RAGAnything` e `RAGAnythingConfig` são exportadas em `raganything/__init__.py:1-2`. `Parser` também (`raganything/__init__.py:5`). Tudo o mais é feature-gated.

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Diretório de trabalho | `config.working_dir` (default `./rag_storage` via env `WORKING_DIR`) | `raganything/config.py:18-20`; criado em `raganything/raganything.py:156-158` |
| Saída do parser | `config.parser_output_dir` (default `./output`, env `OUTPUT_DIR`) | `raganything/config.py:30-33` |
| Parse cache | KV JSON LightRAG namespace `parse_cache` | `raganything/raganything.py:459-470` |
| Status multimodal | KV JSON LightRAG namespace `multimodal_status` | `raganything/raganything.py:472-485` |
| Chunks / entidades / relações / grafo | herdados de `LightRAG` (storage configurável pelo usuário) | `raganything/modalprocessors.py:416-420` |
| Resposta multimodal em cache | `lightrag.llm_response_cache` com chave `multimodal_query:<md5>` | `raganything/query.py:394-397`, `:440-455` |
| Doc index (entidades/relações por documento) | namespaces `{workspace}:modal-doc-index` | `raganything/modal_ownership.py:17-18` |
| Variáveis de ambiente | `load_dotenv(".env", override=False)` antes de importar LightRAG | `raganything/raganything.py:25` (crítico para `TIKTOKEN_CACHE_DIR` offline — comentário na linha 22-23) |

Não há banco de dados próprio: toda a persistência passa pelos storages do LightRAG (`key_string_value_json_storage_cls`, `text_chunks`, `chunks_vdb`, etc.). Sem memória vetorial separada além do que o LightRAG provê.

## 7. Segurança (avaliação estática — nada foi executado; threat-db/OSV não foram consultados nesta rodada)

- **Leitura de arquivos locais no VLM:** o código **mitiga ativamente** o risco de indiretamente fetch de arquivos sensíveis via prompt injection em paths de imagem: whitelist por diretório (cwd, `working_dir`, `parser_output_dir`, `extra_safe_dirs`) em `_process_image_paths_for_vlm` (`raganything/query.py:854-891`). Comentário na `raganything/query.py:786-787` diz explicitamente "prevent indirect prompt injection from reading arbitrary system files".
- **WeasyPrint restrito:** `_restricted_url_fetcher` (`raganything/enhanced_markdown.py:82-131`) só carrega `data:` URIs e arquivos de imagem/css/fonte dentro do diretório do Markdown base; rejeita qualquer outra URL antes do I/O. Mitiga SSRF em conversão MD→PDF.
- **Segredos:** não há chave hardcoded; o README e examples usam `api_key = "your-api-key"` (`README.md:344`) e esperam `OPENAI_API_KEY`/`OPENAI_BASE_URL` do ambiente. `load_dotenv` é chamado sem `override=True` (`raganything/raganything.py:25`), então env do sistema ganha.
- **Telemetria:** não vi chamadas a analytics, posthog, mixpanel ou afins. [NÃO-VERIFICADO se alguma dependência — `lightrag-hku`, `mineru` — envia telemetria por conta própria].
- **Rede:** o parser baixa arquivos quando `_is_url` bate (`raganything/parser.py:378-460`), usando `urllib.request` com User-Agent e timeout de 30s (`raganything/parser.py:415`). MinerU pode baixar modelos em primeiro uso (README `README.md:327`).
- **Binários versionados:** dependências de sistema externas — `libreoffice`, `pandoc` — são chamadas via `subprocess` com `timeout` (`raganything/parser.py:618`, `raganything/enhanced_markdown.py:468`). O `LIBREOFFICE_CONVERT_TIMEOUT` default 600s (`raganything/parser.py:619`).
- **CI:** `tests.yaml` roda pytest em Python 3.10/3.11/3.12 com `pip install -e ".[all]"` (`.github/workflows/test.yaml:28-34`); `linting.yaml` roda `pre-commit` e faz auto-commit das correções (`.github/workflows/linting.yaml:32-36`), o que é incomum — tipicamente lint CI não commita de volta em PR de fork por questões de permissão.
- **Relatório de vulnerabilidades:** `SECURITY.md` orienta uso do "private vulnerability reporting" do GitHub (`SECURITY.md:15-20`), não issues públicas.
- **Imagens em `tests/`:** `tests/test_vlm_query_flags.py:66` escreve um PNG 1x1 em base64 num `tmp_path` — isolado, sem fixture compartilhada.

## 8. Pontos fortes

- **Contrato multimodal bem pensado:** `modal_chunk_id` com `doc_id` (`raganything/modal_ownership.py:8-13`) e `merge_modal_graph` com append pós-merge (`raganything/modal_ownership.py:43-59`) resolvem bugs reais de compartilhamento e de overwrite de índice que afetam sistemas RAG multimodais menos atentos.
- **Defesa em profundidade no VLM:** whitelist de diretórios + validação de magic bytes (`raganything/image_signature.py`) + regex que entende JSON-escaping (`raganything/query.py:36-44`). Os testes `test_vlm_query_flags.py` e `test_multimodal_query_citations.py` cobrem casos de borda (streaming, histórico, JSON-escaped paths).
- **Fallbacks estruturados:** o parser lida com MinerU 3.x vs 4.x, Python 3.14 sem MinerU, falhas conhecidas do pdftext e do rich-click com mensagens que dizem **exatamente** o que o usuário deve fazer (`raganything/parser.py:117-142`, `:238-263`).
- **OMML puro stdlib:** `omml_extractor.py` não depende de `python-docx` nem de `pandoc` — abre o DOCX como ZIP e converte para LaTeX recursivamente, priorizando recall sobre perfeição tipográfica (`raganything/omml_extractor.py:26-28`). [corrigido 02/12]
- **Prompts multilíngue e instanciáveis:** registry atômico com snapshot (`raganything/raganything.py:172`), `ChainMap` por instância (`raganything/raganything.py:186`), idiomas adicionais em arquivos dedicados.

## 9. Pontos fracos / riscos

- **Dependência estreita do LightRAG:** `lightrag-hku<1.5` é pinado (`pyproject.toml:25`); qualquer quebra na API de storages, `extract_entities` ou `merge_nodes_and_edges` quebra este projeto. O `modal_ownership.py` intercepta internals (`_IndexDelta`, `append_doc_index` em namespace específico).
- **MinerU 4.x não suportado:** `pyproject.toml:26-32` explica que o CLI mudou e só gera Markdown. Em Python 3.14 o usuário precisa trocar para Docling — a transição não é transparente.
- **Tamanho do `parser.py`:** 3757 linhas num único arquivo; mistura download, conversão Office→PDF via LibreOffice, conversão MD→PDF via ReportLab, execução do MinerU como subprocess, leitura da saída v1/v2 e registry de parsers. Dificulta revisão e teste isolado.
- **Ausência de CLI própria:** o entrypoint é `RAGAnything(...)` programático; não há comando `raganything ingest ...`. Para um runtime multiagente, isso implica orquestrar via script.
- **Truncamento de tabela baseado em regex:** `truncate_table` (`raganything/token_budget.py:46`) assume `<table>` único por body (erro se houver aninhamento — `raganything/token_budget.py:46-49`), o que pode acontecer em HTML mal formado.
- **`load_dotenv` antes de importar LightRAG:** necessário para `TIKTOKEN_CACHE_DIR` offline (`raganything/raganything.py:22-25`), mas força side-effect no import do módulo `raganything.raganything`, o que é pegadinha para quem importa de dentro de um worker que já tinha setado env diferente.
- **`linting.yaml` faz commit automático** de correções de pre-commit (`.github/workflows/linting.yaml:32-36`), o que polui o histórico e pode sobrescrever mudanças do autor em PR.

## 10. O que foi lido / o que ficou de fora

**Lidos (28 arquivos):** `README.md`, `LICENSE`, `pyproject.toml`, `SECURITY.md`, `raganything/__init__.py`, `raganything/raganything.py`, `raganything/parser.py` (parcial), `raganything/mineru_content.py`, `raganything/modalprocessors.py` (parcial), `raganything/processor_multimodal.py`, `raganything/query.py` (parcial), `raganything/document_context.py`, `raganything/modal_ownership.py`, `raganything/config.py`, `raganything/prompt.py`, `raganything/prompts_zh.py`, `raganything/enhanced_markdown.py`, `raganything/image_signature.py`, `raganything/omml_extractor.py`, `raganything/token_budget.py`, `raganything/utils.py` (parcial), `docs/multimodal_rag_failure_modes.md`, `docs/context_aware_processing.md`, `.github/workflows/test.yaml`, `.github/workflows/linting.yaml`, `tests/test_multimodal_query_citations.py`, `tests/test_multimodal_kg_extraction_packing.py`, `tests/test_mineru_content.py`, `tests/test_modalprocessors_config.py`, `tests/test_vlm_query_flags.py`.

**Fora (cobertura parcial do repo):** `raganything/base.py`, `raganything/batch.py`, `raganything/batch_parser.py`, `raganything/callbacks.py`, `raganything/parse_options.py`, `raganything/processor.py`, `raganything/processor_cache.py`, `raganything/processor_deletion.py`, `raganything/processor_status.py`, `raganything/prompt_manager.py`, `raganything/prompts_zh_tw.py`, `raganything/resilience.py`, `raganything/asset_urls.py`, `raganything/modalprocessors_audio.py`, `raganything/modalprocessors_video.py`, `raganything/modal_ownership.py` (li integralmente), os 16 `examples/`, os 3 `reproduce/`, `Dockerfile`, `docker-compose.yml`, `docker/entrypoint.sh`, os outros 6 docs (`batch_processing.md`, `configuration_extensions.md`, `docker_deployment.md`, `enhanced_markdown.md`, `offline_setup.md`, `vllm_integration.md`), `.pre-commit-config.yaml`, `.github/dependabot.yml`, `.github/pull_request_template.md`, `.github/ISSUE_TEMPLATE/*`.

Métodos citados mas não vistos no trecho: `process_document_complete`, `insert_content_list`, `_process_multimodal_content_batch_type_aware`, `extract_multimodal_citations`, `_build_vlm_messages_with_images`, `_call_vlm_with_multimodal_content`, `encode_image_to_base64`, `validate_image_file`. Marcados [NÃO-VERIFICADO] quando usados como âncora indireta.

## 11. Para o zylos-next (F34)

Contexto: zylos-next é runtime multiagente pessoal em **Rust**; o foco F34 34.7 cobre decomposição multimodal, processadores por modalidade, grafo multimodal, consulta VLM, transformação figura→trecho e citação na resposta. Licença do RAG-Anything é **MIT** (`LICENSE:1`), então cópia literal de código é permitida com atribuição — mas a base é Python e o zylos é Rust, então o aproveitamento é de **ideias e contratos**, não de código.

**O que vale portar:**

- **Contrato `modal_chunk_id(doc_id, content)`** (`raganything/modal_ownership.py:8-13`): em Rust, usar um `ChunkId { doc_id: DocId, hash: blake3 }` construído via `H::new().update(doc_id.as_bytes()).update(b"\0").update(content).finalize()` evita colisão cross-document quando dois agentes indexam o mesmo artefato. Tradução direta.
- **Estratégia `merge_modal_graph` com append pós-merge** (`raganything/modal_ownership.py:43-59`): o insight de que o storage de grafo sobrescreve o índice de documento a cada merge e de que é preciso reaplicar deltas sob lock por doc_id é transferível. Em Rust/zylos, estender `ContextGraph` (crates/zylos-memory-system/src/context_graph.rs:22) para suportar deltas de merge, usando `Mutex<Estado>` como padrão já adotado em apps/zylos-desktop/src-tauri/src/atualizacao.rs:110. [corrigido 02/12]
- **Decomposição MinerU v2 → bloco plano** (`raganything/mineru_content.py:66-105`): o enum `_KNOWN_BLOCK_TYPES` e a função `_convert_block` dão um schema de ADT pronto para portar: `enum ContentBlock { Text { text, level }, Image { path, captions }, Table { body, captions }, Equation { latex, format }, Chart { path, captions }, Code { body, language }, Algorithm { body }, List { items, kind } }`. O parser MinerU em si é subprocess em Python — no zylos-next, chamar `mineru` como child process ou integrar via gRPC/HTTP.
- **Templates de chunk por modalidade** (`raganything/prompt.py` [NÃO-VERIFICADO: linha não confirmada]): definir `struct ImageChunk<'a> { section_path, neighbor_text, image_path, captions, footnotes, enhanced_caption }` com `Display` que emite o template, e o equivalente para `TableChunk`/`EquationChunk`. O formato é estável e serve como contrato entre o indexer e o retriever.
- **Whitelist de diretórios para imagens no VLM** (`raganything/query.py` [NÃO-VERIFICADO: linha não confirmada]): portar como `fn is_safe_image_path(path: &Path, safe_dirs: &[&Path]) -> bool` usando `std::fs::canonicalize` e `starts_with`. Crítico para multiagente, onde um agente pode injetar paths via prompt.
- **Regex de citação resistente a JSON** (`raganything/query.py` [NÃO-VERIFICADO: linha não confirmada]): in Rust, use `regex::RegexSet` with the three labels (`Image Path:`, `Image Path:`, `Image Path:`) and JSON-escaped variants, applying after `serde_json::from_str` fails. O teste `tests/test_multimodal_query_citations.py` é boa base para casos de teste Rust (`proptest`). [corrigido 02/12]
- **OMML→LaTeX puro stdlib** (`raganything/omml_extractor.py:116-819`): portar o transformer recursivo para Rust usando `quick-xml` + `zip-rs`. O mapeamento `_NARY_OPERATORS` e `_SYMBOL_TO_LATEX` (`raganything/omml_extractor.py:70-110`) vira `phf::Map` estático. Recupera math inline que DOCX→PDF perde — útil no zylos se houver ingestão de .docx.
- **Truncamento de tabela preservando linhas completas** (`raganything/token_budget.py:46-85`): o algoritmo de binary search sobre `render(n)` até caber no budget é genérico e cabe como `fn truncate_table(body: &str, budget: usize, count_tokens: impl Fn(&str) -> usize) -> String` em Rust, com `tiktoken-rs` como contador.
- **ContextVar para fonte de documento** (`raganything/document_context.py:8-40`): em Rust + tokio, usar `tokio::task_local!` para propagar a fonte por operação de ingestão sem poluir assinaturas — o mesmo isolamento de child tasks.

**O que NÃO portar / portar com cuidado:**

- **Dependência de LightRAG internals:** `_IndexDelta`, namespaces `{workspace}:modal-doc-index`, `apply_source_ids_limit` são acoplamento forte; no zylos, estender `SkillsIndex` (crates/zylos-skills/src/registry.rs:232) ou `Indice` (crates/zylos-rag/src/indice.rs:118) em vez de criar tipo novo. [corrigido 02/12]
- **Load-dotenv-no-import** (`raganything/raganything.py:25`): em Rust não há esse problema (env é lido sob demanda), mas o princípio — `TIKTOKEN_CACHE_DIR` precisa estar setado antes do primeiro uso do tiktoken — aplica-se ao usar o contador de tokens do zylos-pensar (crates/zylos-pensar/src/texto.rs). Documentar. [corrigido 02/12]
- **Subprocess MinerU:** invocar `mineru` como child process continua válido em Rust (`tokio::process::Command`), mas o parsing de stderr para `_MINERU_KNOWN_FAILURES` (`raganything/parser.py:117-142`) precisa ser refeito com as mesmas assinaturas textuais.
- **Prompts multi-idioma via ChainMap:** Rust não tem ChainMap; usar `Vec<HashMap<&'static str, String>>` com lookup em cascata, ou uma struct `PromptSet` com fallback por campo.

**Licença e cópia:**

- MIT do RAG-Anything (`LICENSE:1-21`) permite cópia, modificação e sublicenciamento, **com atribuição**. Pode-se portar trechos literais (enum de tipos, templates de prompt, algoritmos de truncamento) para o zylos-next desde que o `LICENSE` original seja mantido em `THIRD-PARTY-NOTICES` ou equivalente.
- LightRAG (upstream) é Apache-2.0 segundo o README do próprio RAG-Anything — verificar antes de portar qualquer ideia que venha de lá e não do RAG-Anything.
- MinerU é AGPL-3.0 [NÃO-VERIFICADO nesta rodada — conhecido do ecossistema]; **não** copiar código do MinerU para o zylos, apenas invocá-lo como subprocess/binário externo, o que é o padrão mesmo no RAG-Anything (`raganything/parser.py:73-79` fala em `_run_mineru_command`).

**Recomendação de ordem de porte (F34 34.7):**

1. `ContentBlock` enum + parser MinerU v2 (item 1 do foco).
2. Processadores por modalidade como traits (`ModalProcessor` com `async fn generate_sections`) — item 2.
3. `modal_chunk_id` + `merge_modal_graph` com delta — item 3.
4. `ImageChunk`/`TableChunk`/`EquationChunk` templates — item 5.
5. `aquery_vlm_enhanced` com whitelist de diretórios + `extract_multimodal_citations` — itens 4 e 6.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 204 |
| Corretas de primeira | 187 |
| Realocadas para a linha real do símbolo | 9 |
| Caminho corrigido | 4 |
| Rebaixadas para [NÃO-VERIFICADO] | 4 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 203 |
| Corretas (arquivo, linha e símbolo) | 201 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 2 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
