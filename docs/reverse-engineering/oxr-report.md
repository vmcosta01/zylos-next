# Relatório de engenharia reversa por leitura: SoMarkAI/OXR
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
|---|---|
| repo | `SoMarkAI/OXR` (clone raso) |
| commit e data | `b2ee4ac12ed220bf7fefa74951babf0d3b05e766` · 2026-11-06T23:20:34+09:00 |
| licença | `LICENSE` (linhas 1–12): **"OXR Open Source License"** = Apache 2.0 + termos adicionais ("Thresholds and Commercial License"). Os termos adicionais têm precedência em conflito (`LICENSE:7-9`). **Não é licença OSI canônica**; ver cláusula comercial antes de redistribuir ou embutir em produto pago. |
| linguagens | Python 3.10+ dominante (105 `.py`); JS (8), CSS (4), YAML (1); fontes TTF/WOFF/WOFF2 (60) e assets PNG/JPG (3) versionados |
| arquivos versionados | **208** (`git ls-files \| wc -l`) |

Não é repo trivial: 208 arquivos, pipeline real em `oxr/pipeline/`, serviços auxiliares em `services/layout_analyze/dfine_la/`, suíte de testes em `tests/unit/`, entrypoint Docker "allinone". A rodada esperava "modelo 1,3B para PDF/imagem → Markdown/JSON com coordenadas", o código confirma integralmente (`oxr/pipeline/models.py:4-22`, `oxr/pipeline/orchestrator.py:85-98`).

## 2. Propósito e público

O README diz "turn documents into Agent-Friendly data" (`README.md:11`). O código faz: pipeline de parsing que recebe PDF ou imagem, devolve Markdown e/ou JSON com bounding boxes por bloco. Público: sistemas de RAG / agentes que precisam ingerir documentos complexos (tabelas, fórmulas, estruturas químicas, código) preservando estrutura e geometria. Esperado pela rodada como **candidato a extrator local do 34.7**, confirmado: é exatamente esse o perfil (entrada multimodal, saída estruturada com coordenadas, modelo local via vLLM).

## 3. Arquitetura e stack

- **Runtime**: Python 3.10+, asyncio nativo (`oxr/pipeline/orchestrator.py:2`), FastAPI (`oxr/server/app.py:4`), Uvicorn (`pyproject.toml:12`).
- **Dois modelos separados, plugáveis**:
  - **Layout Analysis**, D-FINE Stage-2 B2 (HGNetv2 + HybridEncoder + DFINETransformer) servido por HTTP próprio em `services/layout_analyze/dfine_la/api.py:48-101`. Cliente em `oxr/model/layout_client.py:10-62` fala com `/inference` via `httpx.AsyncClient`.
  - **OXR (reconhecimento + reading order)**, modelo de 1,3B servido por endpoint **OpenAI-compatible** (`oxr/model/client.py:51-99` usa `AsyncOpenAI` com `api_key="EMPTY"`). Na prática vLLM (`docker/allinone_entrypoint.py:173-200`).
- **Pipeline** (`oxr/pipeline/orchestrator.py:126-338`): decode → `analyze_layouts` → reading order + recognition em paralelo (`gather_cancel_on_error`) → dedupe em várias camadas → assemble (Markdown/JSON).
- **All-in-one container** em `docker/allinone_entrypoint.py` supervisiona três processos (D-FINE, vLLM, API OXR) com healthcheck HTTP e shutdown por process group.
- **Sem frontend próprio além de demo estático** em `oxr/server/app.py:44-50`.

## 4. Funcionalidades principais

| Faz | Onde | Como |
|---|---|---|
| Decode PDF/imagem | `oxr/pipeline/orchestrator.py:60-82` | `pdf_to_images` para `.pdf`; `cv2.imdecode` para o resto; valida dimensões. |
| Layout analysis em lotes | `oxr/pipeline/layout.py:49-94` | Batch de `batch_size` imagens, `Semaphore(max_concurrency)`, retry de lote inteiro em falha, cancelamento de irmãos em erro (`gather_cancel_on_error`). |
| NMS por classe + score threshold | `oxr/pipeline/postprocess/layout_postprocess.py:69-88`, `90-181` | IoU por classe (`nms_iou_threshold=0.6` default), clipping à dimensão da imagem, 12 classes mapeadas em `LA_CLASS_ID_TO_BLOCK_TYPE`. |
| Reading order (modelo) | `oxr/pipeline/reading_order.py:192-283` | Prompt com bboxes normalizados a 1000×1000 (`oxr/model/prompts.py:65-98`), saída = permutação estrita de IDs 0..N-1; retries com backoff; `max_tokens = min(cfg, max(16, 4·N))`. |
| Fallback / reparo de reading order | `oxr/pipeline/reading_order.py:131-189` | `repair_incomplete_reading_order` (até 2 IDs faltando) e `supplement_incomplete_reading_order` (XY-Cut++ injeta omissões preservando pares do modelo). Fallback puro `xycut_plus_order` (`oxr/pipeline/xycut_order.py:48-76`) só após exaustão. |
| Recognition por tipo | `oxr/pipeline/recognition.py:70-89`, `91-218` | Roteia `BlockType` para `recognize_text/table/formula/code/chemical_structure`; `PICTURE` vira asset de imagem sem OCR; retry em `finish_reason=="length"` com `repetition_penalty=1.1` (texto) ou downscale 0.75× (tabela). |
| Dedupe em camadas | `oxr/pipeline/orchestrator.py:201-224` | `cross_category_dedupe` (Text↔Formula exatos, `oxr/pipeline/postprocess/cross_category_dedupe.py:33-76`), `visual_parents`, `complete_text`, `exact_text`, `full_overlaps`. |
| Fórmula: numeração externa | `oxr/pipeline/postprocess/formula_postprocess.py:210-256, 380-420` | Extrai `\tag`, `\eqno`, `\leqno` para blocos `FORMULA_NUMBERING_ROLE` separados; `space_markdown_math` afasta `\\` de parênteses adjacentes. |
| Tabela HTML↔Markdown | `oxr/pipeline/postprocess/table_postprocess.py:5-15` | `html_table_to_markdown` se `element_formats.table=="markdown"`; senão HTML limpo. |
| Endpoint sync | `oxr/server/routes.py:294-334` | `POST /v1/parse/sync` com `UploadFile`, `api_key`, `output_formats`, `feature_config`, `extra`, `element_formats`. |
| Endpoint async + polling | `oxr/server/routes.py:336-401` | `POST /v1/parse/async` → `BackgroundTasks` → `MemoryTaskStore`; `POST /v1/parse/async_check` consulta status. |
| Supervisão "allinone" | `docker/allinone_entrypoint.py:439-450` | Spawna D-FINE, vLLM e OXR em process groups, valida plugin vLLM, healthcheck HTTP com timeout. |

## 5. Modelo de extensão / integrações / APIs expostas

- **Layout model substituível**: `settings.layout_analyze_model.url` aponta para qualquer serviço que responda `POST /inference` com `{status:"success", data:{labels,boxes,scores}}` (`oxr/model/layout_client.py:43-54`, `oxr/pipeline/postprocess/layout_postprocess.py:90-181`). README promete "pluggable layout analysis" (`README.md:50-54`), o código confirma: basta trocar a URL.
- **OXR model substituível**: qualquer endpoint OpenAI-compatible (`oxr/model/client.py:66-74`). `model_name` configurável.
- **API HTTP estável**: `/v1/parse/sync`, `/v1/parse/async`, `/v1/parse/async_check`, `/demo` (estático). Esquema de resposta em `oxr/server/schemas.py`.
- **CLI**: entry point `oxr = oxr.cli.main:app` (`pyproject.toml:23`), Typer. [NÃO-VERIFICADO] conteúdo de `oxr/cli/` (não incluído na evidência).
- **Plugin vLLM**: `plugins/vllm/pyproject.toml` validado em `docker/allinone_entrypoint.py:368-386`; instalado `--no-deps --no-build-isolation` (`docker/allinone_entrypoint.py:433-436`).
- **Não há** webhook, MCP, A2A, fila persistente nem plugin system além do vLLM.

## 6. Estado, persistência, memória

- **Estado de tarefas async em memória**: `MemoryTaskStore` em `oxr/server/queue/memory_store.py:17-50`, `Dict[str, Dict]` + `asyncio.Lock`. **Não sobrevive a restart**. Sem SQLite, sem Redis, sem WAL.
- **Modelos em disco**: checkpoints PyTorch (`services/layout_analyze/dfine_la/model/model.py:98-125`) e weights `model.safetensors` do OXR (validados em `docker/allinone_entrypoint.py:368-386`).
- **Assets de demo**: `ImageAssets` em `oxr/pipeline/orchestrator.py:115-123` grava imagens de tabelas/figuras em `settings.pipeline.image_output_dir` ("outputs").
- **Sem cache de resultados, sem fila durable, sem histórico de parses**. Para uso em produção multi-worker o `MemoryTaskStore` é inadequado, o próprio server usa `workers=1` em `docker/allinone_entrypoint.py:211`.

## 7. Segurança

- `api_key` é **parâmetro obrigatório** em todos os endpoints (`oxr/server/routes.py:297, 341, 383`) mas **nunca é validado**, o free API usa `"dummy"` (`README.md:160`). Sem autenticação real.
- **Semaphore de concorrência** por modelo (`oxr/model/client.py:76-89`, `oxr/pipeline/layout.py:75`) evita sobrecarga.
- **Validação rigorosa de inputs**: `_parse_output_formats`, `_parse_model_option` com ranges (`oxr/server/routes.py:45-49`), `_parse_element_formats` recusa chaves desconhecidas.
- **Hardening de prompts de leitura**: regex `_READING_ORDER_PATTERN` (`oxr/pipeline/reading_order.py:21`) rejeita qualquer saída não-permutação; logging **nunca** grava `raw_text` do documento, só `raw_sha256` (`oxr/pipeline/reading_order.py:24-44`, teste em `tests/unit/test_reading_order.py:269-313`).
- **Sem PII filter, sem rate limit por IP, sem CORS configurado, sem TLS terminação**, sem sandbox de código do modelo.
- **Model weights**: `weights_only=True` no `torch.load` (`services/layout_analyze/dfine_la/model/model.py:111`), protege contra pickle malicioso.
- **Confiança no layout service**: `_validate_response` em `docker/allinone_entrypoint.py:276-292` confere `status=="healthy"` e presença do `served_model_name` no `/v1/models` do vLLM.

## 8. Build, testes, CI

- **Build**: `pyproject.toml` (setuptools ≥77, PEP 621). Package `oxr*` + `oxr.server.demo/**`.
- **Testes**: `tests/unit/` (31 arquivos). Cobertura visível na evidência: `test_reading_order.py`, `test_assembler.py`, `test_layout_pipeline.py`, `test_recognition_routing.py`, testes **substanciais** com `monkeypatch` de clientes, validação de retry, cancelamento, fallback XY-Cut++. Usam `pytest`, `asyncio.run`, `caplog`.
- **CI**: `.github/` **não** aparece na evidência → [NÃO-VERIFICADO] se há workflow.
- **Linters**: [NÃO-VERIFICADO] (não há `ruff.toml`, `pyproject.tool.ruff`, `.pre-commit-config.yaml` visíveis).

## 9. Pontos de atenção e riscos

- **Licença híbrida**: `LICENSE:7-12` diz "Apache 2.0 **subject to additional terms**" e a seção 1 já fala em "Thresholds and Commercial License". O trecho visível corta antes dos limites, mas a cláusula de precedence (`LICENSE:8-9`) indica que uso comercial acima de certo volume exige licença paga. **Não é Apache puro**: redistribuição/embutimento em SaaS exige ler o `LICENSE` inteiro e o `NOTICE`.
- **Model weights**: README aponta HuggingFace/ModelScope (`pyproject.toml:29-30`). Os pesos do OXR e do D-FINE podem ter licença própria (tipicamente restritiva em modelos SOTA chineses), [NÃO-VERIFICADO] o `LICENSE` do repositório de pesos.
- **Estado async em memória**: inaceitável para produção distribuída (`oxr/server/queue/memory_store.py:17-50`).
- **`api_key` decorativo** (`oxr/server/routes.py:297`). Qualquer cliente passa.
- **Dependência de vLLM específico** (`docker/allinone_entrypoint.py:420-425`): checa `vllm==0.25.1`, `torch==2.11.0+cu130`, `transformers==5.13.1`, versões travadas, upgrade é breaking.
- **GPU obrigatória para D-FINE em modo saudável** (`services/layout_analyze/dfine_la/runtime.py:19-20`); CPU só funciona se `device="cpu"` explícito.
- **Sem AGPL**, então a restrição é puramente a cláusula comercial da licença OXR. Copiar código = risco; **aproveitar ideias** (arquitetura de pipeline, fallback XY-Cut++, dedupe em camadas) é seguro dentro dos limites da Apache 2.0 subjacente.

## 10. Escopo da leitura

**Lido** (âncoras verificadas): `LICENSE`, `README.md`, `pyproject.toml`, `oxr/pipeline/{orchestrator,recognition,layout,assembler,reading_order,xycut_order,concurrency,models}.py`, `oxr/model/{client,layout_client,prompts}.py`, `oxr/config/settings.py`, `oxr/server/{app,routes,schemas}.py`, `oxr/server/queue/memory_store.py`, `oxr/pipeline/postprocess/{table,formula,layout,cross_category_dedupe}_postprocess.py`, `services/layout_analyze/dfine_la/{runtime,api,preprocess}.py`, `services/layout_analyze/dfine_la/model/model.py`, `tests/unit/{test_reading_order,test_assembler,test_layout_pipeline,test_recognition_routing}.py`, `docker/allinone_entrypoint.py`.

**Fora do escopo** (não incluído na evidência, [NÃO-VERIFICADO]): `oxr/cli/`, `oxr/utils/{pdf,image,table}.py`, `oxr/pipeline/postprocess/{assembly,json,picture,text,chemical_structure,overlap,exact_text,full_overlap}_*`, `oxr/pipeline/_vendor/xycut_plus_plus.py`, `oxr/server/demo_api.py`, `oxr/server/demo/`, `services/layout_analyze/dfine_la/{config,confidence,cuda_graph,backbone,decoder,encoder,postprocessor}.py`, `docs/`, `assets/`, workflows de CI, `NOTICE`, `README_CN.md`.

## 11. Para o zylos-next (F34)

**O que construir, como (Rust) e por quê**

- **Extrator local multimodal baseado no padrão OXR** para alimentar o 34.7: estender `crates/zylos-vlm-ocr` (crates/zylos-vlm-ocr/src/client.rs:30) para falar HTTP com um endpoint OpenAI-compatible (vLLM/llama.cpp) e um endpoint de layout (D-FINE ou YOLO próprio), reutilizando o padrão de sidecar OCR já existente. Reimplementar em Rust apenas o **pipeline de orquestração** (crop, batching, dedupe, assemble). [corrigido 02/12]
- **Módulos Rust reaproveitáveis**:
  - `reading_order.rs`, parser de permutação estrita + reparo por XY-Cut++ (portar `oxr/pipeline/reading_order.py:21-189`). Motivo: é lógica puramente determinística, sem dependência de GPU, e hoje o zylos não tem tipos nomeados `ReadingOrder`, `XYCut`, `LayoutAnalysis`, `TableParse` ou `FormulaLaTeX`, mas possui lógica de extração estruturada em `crates/zylos-rastreador/src/extrair.rs:215` (`Campo`) e `crates/zylos-vlm-ocr/src/types.rs:8` (`ElementType`). [corrigido 02/12]
  - `dedupe.rs`, as quatro camadas de dedupe (`cross_category`, `visual_parents`, `complete_text`, `exact_text`) são candidatos ótimos a Rust: hashes, IoU, normalização.
  - `bbox.rs`, estender `crates/zylos-vlm-ocr/src/types.rs` (que já tem `ElementType` em types.rs:8 e `BBox` em types.rs:21, usado também em svg.rs:342-354) com os 13 `BlockType` do OXR (`oxr/pipeline/models.py:4-22`). [corrigido 02/12]
- **Por quê**: o OXR entrega **JSON estruturado com bbox por bloco** (`oxr/pipeline/orchestrator.py:253-267`), exatamente o que falta ao RAG multimodal do zylos para indexar tabelas/fórmulas mantendo geometria. Hoje `zylos-vlm-ocr` é sidecar para OCR genérico; não há pipeline de **document parsing** com reading order aprendido.

**O que o zylos já tem na área**

- `crates/zylos-vlm-ocr`, sidecar VLM OCR (dots.mocr compatível) com `BBox` (`crates/zylos-vlm-ocr/src/svg.rs:349-354`). Cobre OCR de imagem, **não** parsing de documento multi-página com layout + reading order.
- `crates/zylos-rag`, `Embeddings` + `pedacos` (chunking com sobreposição). Não ingere bbox nem lê estrutura de tabela/fórmula.
- `crates/zylos-browser`/`zylos-browser-persistent`, coleta web, não parsing de PDF.
- `crates/zylos-rastreador`, Markdown limpo, OpenGraph, JSON-LD, seletores CSS. Só para HTML.
- Nenhum crate fala OpenAI-compatible para visão; nenhum faz NMS por classe; nenhum tem `BlockType` nem dedupe em camadas.

**Veredito final**

**ADOTAR (34.7)**, padrão de pipeline (layout service + recognition service OpenAI-compatible + reading order reparado por XY-Cut++ + dedupe em camadas + JSON com bbox) vira a espinha dorsal do RAG multimodal local. Motivo: cobre exatamente o buraco do 34.7 (ingestão de documentos complexos com geometria), `zylos-vlm-ocr` é insuficiente, e a arquitetura é **ideia reimplementável** em Rust sem tocar em código do repo (licença OXR tem cláusula comercial que recomenda reimplementação limpa, não fork). A porta de entrada é estender `crates/zylos-vlm-ocr` (crates/zylos-vlm-ocr/src/client.rs:30) para consumir os dois sidecars (layout + vLLM) via HTTP, com os parsers determinísticos portados para Rust. [corrigido 02/12]

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 61 |
| Corretas de primeira | 61 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
