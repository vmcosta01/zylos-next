# Catálogo — lote 093

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 5 · descartar 10 · indisponível 35 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [chronotope/humantime](https://github.com/chronotope/humantime) | garimpar | Crate utilitário pequeno, sem unsafe e bem testado, que resolve de vez parsing/formatação de durações e timestamps legíveis por humanos — cabe como dependência simples, não como mecanismo novo de arquitetura. |
| 2 | [vikparuchuri/marker](https://github.com/vikparuchuri/marker) | garimpar | Código Python real e sólido de conversão de PDF/documentos para Markdown com OCR, não integrável diretamente ao Rust do zylos, mas útil como motor externo de ingestão para o RAG e referência para o item multimodal já previsto. |
| 3 | [xberg-io/xberg](https://github.com/xberg-io/xberg) | garimpar | Biblioteca Rust real e robusta de extração de documentos/OCR/chunking/embeddings que alimenta o lado de ingestão do RAG do zylos (F22 e 34.7), mas não substitui nenhum componente central de agentes; vale extrair só o pipeline de ingestão. |
| 4 | [yuliang-liu/monkeyocr](https://github.com/yuliang-liu/monkeyocr) | garimpar | Pipeline real de parsing de documentos (layout+OCR+tabelas+fórmulas) em Python com API FastAPI; só serve ao zylos como serviço externo de ingestão, não como código reaproveitável em Rust, e o plano já cobre RAG multimodal no item 34.7. |
| 5 | [zai-org/glm-ocr](https://github.com/zai-org/glm-ocr) | garimpar | Código real (SDK Python + servidor Flask + app FastAPI/web) que empacota o modelo GLM-OCR como serviço de OCR; não é mecanismo Rust reaproveitável diretamente, mas o padrão self-hosted (vLLM/SGLang) cabe como provedor externo de OCR no gateway (F28), útil ao RAG multimodal (34.7). |
| 6 | [bytecodealliance/target-lexicon](https://github.com/bytecodealliance/target-lexicon) | descartar | Biblioteca utilitária madura de triples LLVM, sem mecanismo de agente; no máximo dependência transitiva (wasmtime), nada a assimilar como código próprio |
| 7 | [dgryski/semgrep-go](https://github.com/dgryski/semgrep-go) | descartar | Coleção de regras YAML do Semgrep/ruleguard para Go, sem mecanismo reaproveitável para um projeto Rust de agentes de IA. |
| 8 | [fusion-engineering/rust-git-version](https://github.com/fusion-engineering/rust-git-version) | descartar | Macro proc-macro para embutir versão do git em tempo de compilação; utilidade genérica minúscula, nada ligado a agentes, gateway, sandbox ou qualquer área do zylos. |
| 9 | [glittercowboy/get-shit-done](https://github.com/glittercowboy/get-shit-done) | descartar | Framework TypeScript/Node de orquestração de planos para o Claude Code (fases, worktrees, CLI própria); código real e maduro, mas em JS e com mecanismos que o plano do zylos já cobre ou dispensa. |
| 10 | [hashicorp-forge/semgrep-rules](https://github.com/hashicorp-forge/semgrep-rules) | descartar | Não há código Rust ou mecanismo executável: o repositório contém apenas regras Semgrep para Terraform (pares .tf/.yml) sem trechos de código central; nada se aplica ao zylos. |
| 11 | [hawkw/matchers](https://github.com/hawkw/matchers) | descartar | Biblioteca minúscula de casamento de regex sobre streams fmt::Write/io::Write, sem relação com agentes, gateway, sandbox ou qualquer fase do plano do zylos. |
| 12 | [hkuds/openspace](https://github.com/hkuds/openspace) | descartar | Pesquisa acadêmica de autoevolução de agentes em Python (arena/benchmark, skill engine, desktop control via pyautogui), sem mecanismo Rust reaproveitável que o plano já não cubra melhor |
| 13 | [threethan/lightninglauncher](https://github.com/threethan/lightninglauncher) | descartar | Launcher Android (Java) para Quest/TV/VR: sem relação com visão/OCR nem com qualquer subsistema do zylos; código real, mas domínio totalmente alheio. |
| 14 | [ub-mannheim/tesseract](https://github.com/ub-mannheim/tesseract) | descartar | OCR em C++ maduro e independente, sem mecanismo reaproveitável em Rust para o zylos, e o plano já cobre RAG multimodal e ingestão de documentos de outra forma. |
| 15 | [xinnan-tech/xiaozhi-esp32-server](https://github.com/xinnan-tech/xiaozhi-esp32-server) | descartar | Servidor de assistente de voz para hardware ESP32 (Java/Python/Vue/JS), sem mecanismo reaproveitável ao núcleo Rust do zylos; a categoria VISAO_E_OCR antiga não corresponde ao que o código faz. |
| 16 | [9aoyang/stackpilo](https://github.com/9aoyang/stackpilo) | indisponível | repositório inexistente ou privado |
| 17 | [ai/ornith-1](https://github.com/ai/ornith-1) | indisponível | repositório inexistente ou privado |
| 18 | [ai/rtk](https://github.com/ai/rtk) | indisponível | repositório inexistente ou privado |
| 19 | [alex-devhub/project-666](https://github.com/alex-devhub/project-666) | indisponível | repositório inexistente ou privado |
| 20 | [alexjordandev/usefulprompts](https://github.com/alexjordandev/usefulprompts) | indisponível | repositório inexistente ou privado |
| 21 | [ansolbini-oss/bini-zzang](https://github.com/ansolbini-oss/bini-zzang) | indisponível | repositório inexistente ou privado |
| 22 | [anthropic/prompting-claude-fable-5](https://github.com/anthropic/prompting-claude-fable-5) | indisponível | repositório inexistente ou privado |
| 23 | [anthropics/anthropic](https://github.com/anthropics/anthropic) | indisponível | repositório inexistente ou privado |
| 24 | [anthropics/computer-use](https://github.com/anthropics/computer-use) | indisponível | repositório inexistente ou privado |
| 25 | [anthropics/understand-anything](https://github.com/anthropics/understand-anything) | indisponível | repositório inexistente ou privado |
| 26 | [avencores/goida-vpn-configs](https://github.com/avencores/goida-vpn-configs) | indisponível | repositório inexistente ou privado |
| 27 | [berriai/self-impro](https://github.com/berriai/self-impro) | indisponível | repositório inexistente ou privado |
| 28 | [binary-cats/laravel-webhooks](https://github.com/binary-cats/laravel-webhooks) | indisponível | repositório inexistente ou privado |
| 29 | [boris-cherny/claude-code](https://github.com/boris-cherny/claude-code) | indisponível | repositório inexistente ou privado |
| 30 | [bwbernardweston18/nemovideo-ai-video-tools](https://github.com/bwbernardweston18/nemovideo-ai-video-tools) | indisponível | repositório inexistente ou privado |
| 31 | [centerforaisafety/helm](https://github.com/centerforaisafety/helm) | indisponível | repositório inexistente ou privado |
| 32 | [colwill/axon](https://github.com/colwill/axon) | indisponível | repositório inexistente ou privado |
| 33 | [cosmos/cosmos-legacy](https://github.com/cosmos/cosmos-legacy) | indisponível | repositório inexistente ou privado |
| 34 | [curiosityarc/modo](https://github.com/curiosityarc/modo) | indisponível | repositório inexistente ou privado |
| 35 | [dev/repowise](https://github.com/dev/repowise) | indisponível | repositório inexistente ou privado |
| 36 | [dolfrin/sentinel-kb](https://github.com/dolfrin/sentinel-kb) | indisponível | repositório inexistente ou privado |
| 37 | [dot-app/onyx](https://github.com/dot-app/onyx) | indisponível | repositório inexistente ou privado |
| 38 | [drfiya/semantic-cluster-engine](https://github.com/drfiya/semantic-cluster-engine) | indisponível | repositório inexistente ou privado |
| 39 | [efymax/hedgie-wealth-view](https://github.com/efymax/hedgie-wealth-view) | indisponível | repositório inexistente ou privado |
| 40 | [ejlee-0924/jelly-pet](https://github.com/ejlee-0924/jelly-pet) | indisponível | repositório inexistente ou privado |
| 41 | [emiller-dev/qrpinger](https://github.com/emiller-dev/qrpinger) | indisponível | repositório inexistente ou privado |
| 42 | [filipwie108/github-666](https://github.com/filipwie108/github-666) | indisponível | repositório inexistente ou privado |
| 43 | [fireflysentinel/namejam](https://github.com/fireflysentinel/namejam) | indisponível | repositório inexistente ou privado |
| 44 | [foo/bar](https://github.com/foo/bar) | indisponível | repositório inexistente ou privado |
| 45 | [gigagookbob/plansmith](https://github.com/gigagookbob/plansmith) | indisponível | repositório inexistente ou privado |
| 46 | [henriquebastos/visual-explainer](https://github.com/henriquebastos/visual-explainer) | indisponível | repositório inexistente ou privado |
| 47 | [hir4ta/mumei](https://github.com/hir4ta/mumei) | indisponível | repositório inexistente ou privado |
| 48 | [hirokitanaka/meal-tracker](https://github.com/hirokitanaka/meal-tracker) | indisponível | repositório inexistente ou privado |
| 49 | [hq/snapotter](https://github.com/hq/snapotter) | indisponível | repositório inexistente ou privado |
| 50 | [mentatalbans/hyperclaw](https://github.com/mentatalbans/hyperclaw) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### chronotope/humantime — garimpar

- Código: 14 arquivos, 60 KB; linguagens: rs 6 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE na raiz))
- Serve ao zylos: Cairia bem como dependência em pontos que recebem durações de humanos: CLI (`zylos mcp`, timeouts), config de provedores/gatilhos (`gatilhos.toml`), `expires_at` do F15 e agenda do F32.7, e na formatação de rastros/logs. Substituir parsing ad-hoc de tempo sem trazer chrono. Não é peça de arquitetura, é utilitário transversal.
- Já no plano: não

✓ Parser de duração em formato livre ('15days 2min 2s') com aritmética checked e erros tipados com offset de byte — `src/duration.rs` · `parse_duration`
✓ Parse e formatação RFC3339 de timestamps com precisão configurável (segundos até nanos), sem dependência de chrono — `src/date.rs` · `parse_rfc3339`
✓ Parser fraco para entrada humana ('2018-02-14 00:28:07'), aceitando T/Z/+00:00 opcionais — `src/date.rs` · `parse_rfc3339_weak`
✓ Wrappers Duration e Timestamp com FromStr/Display para uso direto em parsing de CLI e config — `src/wrapper.rs` · `Duration`
✓ Formatador de timestamp que escreve direto em buffer de 30 bytes, mais rápido que chrono (comparado nos benches) — `benches/datetime_format.rs` · `rfc3339_humantime_seconds`
✓ Unidades de tempo suportadas incluem semanas, meses e anos, com conversão para segundos/nanos — `src/duration.rs` · `Unit`
✓ Caixa marca #![forbid(unsafe_code)] e tem cargo-deny e CI configurados — `src/lib.rs` · `format_duration`
✗ Licenças duplas MIT e Apache-2.0 presentes na raiz — `LICENSE-APACHE` · `two_digits`

### vikparuchuri/marker — garimpar

- Código: 277 arquivos, 54 KB; linguagens: py 138 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com MODEL_LICENSE separada para os modelos — conferir pesos antes de usar))
- Serve ao zylos: Não vira código do zylos (é Python com modelos pesados), mas pode rodar como serviço/CLI externo de ingestão de PDF e Office para alimentar o RAG (F22) e o item de RAG multimodal 34.7; os processadores LLM por tipo de bloco (tabelas, equações, descrição de imagem) são referência de arquitetura para o fatiamento por estrutura (22.4).
- Já no plano: F22 (22.4 fatiamento), 34.7 (RAG multimodal) — ingestão de PDF como serviço externo não está coberta

✓ Servidor FastAPI que valida caminho local contra diretório permitido (anti-path-traversal) e converte PDF/documentos para markdown, json, html ou chunks — `marker/scripts/server.py` · `_validate_local_filepath`
✓ Parâmetros tipados de conversão incluem page_range, force_ocr, disable_ocr, strip_existing_ocr, output_format e modos auto/fast/balanced/vllm — `marker/scripts/server.py` · `CommonParams`
✓ Pipeline de conversão em threadpool que retorna texto, imagens codificadas em base64 e metadados — `marker/scripts/server.py` · `_run_conversion_sync`
✓ Monta conjunto mínimo de preditores com quatro modos (no_ocr, fast/indra, balanced, vllm), com OCR ONNX em processo e roteamento para VLM só em páginas problemáticas — `marker/models.py` · `create_model_dict`
✓ Encerra corretamente o servidor de inferência compartilhado no shutdown, evitando processo órfão — `marker/models.py` · `shutdown_models`
✓ Benchmark reprodutível sobre olmOCR-bench com múltiplos workers, medição de throughput em páginas/s e lock para serializar init de CUDA — `benchmarks/inference.py` · `_work`
✓ Normalização de saída markdown para scoring (LaTeX/HTML para Unicode, remoção de escapes e alt-text) — técnica reaproveitável para fatiamento de documentos — `benchmarks/postprocess.py` · `postprocess`

### xberg-io/xberg — garimpar

- Código: 12397 arquivos, 4046 KB; linguagens: rs 2310 arq., java 441 arq., cs 415 arq., kt 397 arq., ex 390 arq.; licença detectada: MIT (modelo: MIT (com partes vendored: libheif-rs MIT, gline-rs Apache-2.0, anno MIT/Apache-2.0; NIF Elixir GPL-3.0 em ADR separado))
- Serve ao zylos: O pipeline de ingestão de documentos (PDF/HEIF/HTML → layout → OCR → chunking → embeddings ONNX locais) pode servir como motor de ingestão do RAG do F22 e do RAG multimodal do 34.7, substituindo partes do fatiamento simples do 22.4. O GLiNER local (crates/xberg-gliner) complementa extração de entidades para memória/indexação. Não serve como agente, gateway nem cockpit — é só a camada de leitura de documentos.
- Já no plano: 22.1, 22.2, 22.3, 22.4, 34.7

✓ OCR em Rust puro com Candle rodando VLMs (TrOCR, PaddleOCR-VL, GLM-OCR) por imagem, com aceleração cuda/metal e saída em markdown estruturado — `crates/xberg-candle-ocr/src/lib.rs` · `CandleOcrOutput`
✓ CLI completa de extração de documentos (extract, batch, detect, cache, doctor, serve) com precedência de configuração e saída JSON — `crates/xberg-cli/src/main.rs` · `Commands`
✓ Inferência GLiNER em span-mode sobre ONNX Runtime para extração de entidades (NER) local — `crates/xberg-gliner/src/engine.rs` · `Gliner`
✓ Chunking e embeddings expostos no binding Node (NAPI-RS): comandos chunk/embed no CLI e enumerações de chunker/embedding backend — `crates/xberg-cli/src/commands/chunk.rs` · `chunk_command`
✓ Distribuição multiplataforma gerada (Node/Python/Android JNI) com WASI como fallback de carregamento — `crates/xberg-node/index.js` · `requireNative`
✓ Shim JNI gerado para Android com runtime tokio compartilhado e pilha de 16 MiB contra overflow em pipelines de OCR — `crates/xberg-jni/src/lib.rs` · `run_or_throw`
✓ Suporte a HEIF/HEIC/AVIF com libheif vendored, com carregamento dinâmico da biblioteca e detecção de ausência — `crates/xberg-libheif/src/lib.rs` · `ensure_available`
✓ Infra de CI extensa por plataforma (GPU, Windows, macOS, mobile, pdfium, paddle) e habilidades documentadas de OCR/layout/chunking — `.github/workflows/ci-gpu.yaml` · `ci-gpu`

### yuliang-liu/monkeyocr — garimpar

- Código: 123 arquivos, 91 KB; linguagens: py 94 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria como serviço externo de parsing de documentos (PDF→markdown com layout, tabelas e fórmulas) para alimentar a ingestão do RAG multimodal do item 34.7 e o fatiamento por estrutura do 22.4, via API HTTP, sem portar código para Rust. Nada do núcleo (PyTorch/GPU) entra no codebase do zylos.
- Já no plano: 34.7 (RAG multimodal: figuras, tabelas e equações ligadas à seção) e 22.4 (fatiamento por estrutura) cobrem o uso final; não há item que cubra OCR/parsing de PDF como serviço

✓ Servidor FastAPI com endpoints de OCR por tarefa (texto, fórmula, tabela) e parse completo de PDF/imagem, com executor de threads e lock de modelo — `api/main.py` · `perform_ocr_task`
✓ Gerenciador de modelo global com checagem de carregamento e lock para inferência síncrona — `api/main.py` · `model_manager`
✓ Parse de pasta em lote com agrupamento por contagem de páginas e pulo de arquivos já processados (skip_processed) — `parse.py` · `parse_folder`
✓ Datasets para PDF, imagem e grupo multiação com aplicação de inferência distribuída via ds.apply(doc_analyze_llm) — `parse.py` · `MultiFileDataset`
✓ Pipeline de página que gera markdown, content_list.json e middle.json a partir do resultado de OCR — `demo/demo.py` · `pipe_ocr_mode`
✓ Renderização de tabelas LaTeX de volta para imagem chamando pdflatex como subprocesso com timeout e limpeza de temporários — `demo/demo_gradio.py` · `render_latex_table_to_image`
✓ Chat sobre imagem via modelo batch_inference sob lock do gerenciador — `demo/demo_gradio.py` · `batch_inference`
✓ Download de pesos (estrutura, reconhecimento, relação) via ModelScope com fallback HuggingFace e verificação de arquivos existentes — `docker/download_models.sh` · `download_models`

### zai-org/glm-ocr — garimpar

- Código: 363 arquivos, 52 KB; linguagens: py 83 arq., tsx 19 arq., ts 15 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O zylos não precisa do código em si (Python, e o modelo são pesos, não código), mas o padrão de serviço self-hosted de OCR com endpoint /glmocr/parse compatível com OpenAI-ish pode entrar como provedor local opcional no F28A e alimentar o RAG multimodal do item 34.7 (figuras/tabelas ligadas a seções). O formato de saída dupla (JSON estruturado + Markdown) é bom contrato para citações do F22.7.
- Já no plano: 34.7 (RAG multimodal) e 28A (provedores locais) cobrem a integração; nada cobre OCR como provedor dedicado

✓ SDK Python com classe de entrada que escolhe automaticamente entre modo MaaS (nuvem) e self-hosted (vLLM/SGLang local) e aceita caminhos, bytes e URLs como entrada — `glmocr/api.py` · `GlmOcr`
✓ Pipeline self-hosted que roda detecção de layout em cpu/cuda:N e OCR paralelo, devolvendo resultados em streaming com PipelineResult — `glmocr/api.py` · `Pipeline`
✓ Servidor Flask opcional com endpoint POST /glmocr/parse que aceita URLs de imagens e responde json_result e markdown_result em formato compatível com MaaS — `glmocr/server.py` · `create_app`
✓ CLI completa para parsing de documentos com subcomando parse, suporte a diretórios recursivos, --set de overrides de config com caminho pontilhado e --mode maas\|selfhosted — `glmocr/cli.py` · `load_image_paths`
✓ App backend FastAPI de demonstração com sistema de tarefas assíncronas (init/shutdown do task system), worker, retry e recovery em etapas separadas (pdf_to_image, layout_ocr, merge_results) — `apps/backend/app/main.py` · `lifespan`
✓ Config tipada com prioridade args > env (ZHIPU_API_KEY) > YAML > defaults e lazy loading de submódulos no pacote — `glmocr/__init__.py` · `load_config`
✗ Deploy multi-GPU com coordenador, workers e utilitários de GPU como exemplo executável para servir o modelo localmente — `examples/multi-gpu-deploy/coordinator.py` · `coordinator`

### bytecodealliance/target-lexicon — descartar

- Código: 19 arquivos, 104 KB; linguagens: rs 7 arq., js 1 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é uma biblioteca de metadados de alvos de compilação, não um mecanismo de agente. Indiretamente já chega via wasmtime/cranelift no executor WASM do F17; não há motivo para depender dela explicitamente nem assimilar código.
- Já no plano: não

✓ Define o tipo Triple com arquitetura, vendor, sistema operacional, ambiente e formato binário, com parse via FromStr — `src/triple.rs` · `Triple`
✓ Expõe a constante HOST gerada em tempo de build com o triple do host atual — `src/host.rs` · `HOST`
✓ O build.rs inclui os fontes e escreve host.rs no OUT_DIR a partir da variável TARGET — `build.rs` · `write_host_rs`
✓ Enumera arquiteturas amplas, incluindo Wasm32/Wasm64 e variantes Pulley — `src/targets.rs` · `Architecture`
✓ Modela convenções de chamada por alvo (SystemV, WindowsFastcall, WasmBasicCAbi) — `src/triple.rs` · `CallingConvention`
✓ Oferece modelo de dados C e larguras de ponteiro por alvo — `src/data_model.rs` · `CDataModel`
✓ Suporte opcional a serialização serde do Triple como string — `src/lib.rs` · `Triple`

### dgryski/semgrep-go — descartar

- Código: 49 arquivos, 21 KB; linguagens: go 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor HTTP em Go que carrega arquivos YAML de regras Semgrep e serve cada regra e 'packs' por rotas /r/ e /p/ — `server/main.go` · `rulesHandler`
✓ Carrega regras via filepath.Walk procurando arquivos .yml e faz unmarshal com yaml.Unmarshal — `server/main.go` · `RuleFile`
✓ Coleção de regras para go-ruleguard escritas em DSL Go, como detecção de conversões desnecessárias — `ruleguard.rules.go` · `unconvert`
✓ Regra que detecta comparação de igualdade de float e swit ch com expressão float — `ruleguard.rules.go` · `floateq`
✓ Regra que aponta retorno de erro nil quando err == nil em vez de valor válido — `ruleguard.rules.go` · `nilerr`
✓ Regra que sugere $x.Redacted() ao logar *url.URL para evitar vazamento de credenciais na URL — `ruleguard.rules.go` · `urlredacted`
✓ Script shell que mede o tempo de execução do semgrep para cada arquivo .yml do diretório — `scripts/bench.sh` · `bench`
✓ Regra que detecta uso de io.ReadFull com checagem de err/n com ordem redundante ou trocada — `ruleguard.rules.go` · `readfull`

### fusion-engineering/rust-git-version — descartar

- Código: 16 arquivos, 14 KB; linguagens: rs 4 arq.; licença detectada: COPYING: Copyright (c) 2017-2020 All rights reserved. (modelo: COPYING: Copyright (c) 2017-2020 All rights reserved (sem licença open source clara; uso exigiria atenção))
- Serve ao zylos: Poderia, no máximo, embutir a versão git no binário do gateway/CLI na release 2.0 — algo trivial que `env!`/build script já cobrem e o plano não pede. Nada de agentes, gateway, cockpit ou sandbox.
- Já no plano: não

✓ Macro procedimental `git_version` que roda `git describe` em tempo de compilação e embute a versão como constante de string — `git-version-macro/src/lib.rs` · `git_version`
✓ Macro `git_submodule_versions` que coleta versões de todos os submódulos recursivamente via `git submodule foreach` — `git-version-macro/src/lib.rs` · `git_submodule_versions`
✓ Fallback configurável para a versão do Cargo (`CARGO_PKG_VERSION`) ou string fixa quando o git falha — `git-version-macro/src/lib.rs` · `git_version_impl`
✓ Parsing dos argumentos nomeados da macro (args, prefix, suffix, cargo_prefix, cargo_suffix, fallback) com verificação de duplicatas — `git-version-macro/src/args.rs` · `Args`
✓ Execução direta do binário `git` via `std::process::Command` (sem libgit2), com tratamento de erro incluindo sinais Unix — `git-version-macro/src/utils.rs` · `run_git`
✓ Registro de dependência de rebuild do cargo sobre `.git/logs/HEAD` e `.git/index` via `include_bytes!` — `git-version-macro/src/utils.rs` · `git_dependencies`
✓ Crate de fachada `#![no_std]` que reexporta as macros e mantém a macro legada `git_describe!` — `git-version/src/lib.rs` · `git_describe`
✓ Teste de integração do comportamento da macro — `git-version/tests/version.rs` · `version`

### glittercowboy/get-shit-done — descartar

- Código: 1854 arquivos, 136 KB; linguagens: ts 171 arq., cjs 107 arq., mjs 19 arq., js 13 arq., sh 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: é um harness em TypeScript para o Claude Code, enquanto o zylos já planeja harness, fases, worktrees e subagentes próprios em Rust (F37, 37.13, 37.15, F31). Ideias pontuais — erros estruturados com códigos tipados e resolução de raiz multi-repo — podem inspirar itens, mas o código não é reaproveitável diretamente.
- Já no plano: F37 (37.1, 37.2, 37.13, 37.15), F31, 34.3

✓ SDK exporta classe que executa planos e roda fases de um marco com orçamento e eventos — `sdk/src/index.ts` · `GSD`
✓ CLI do SDK parseia comandos run/auto/init/query com flags de modelo e orçamento — `sdk/src/cli.ts` · `parseCliArgs`
✓ Carregamento de configuração com normalização de chaves legadas e migração opcional em disco — `sdk/src/configuration/index.ts` · `normalizeLegacyKeys`
✓ Resolução de raiz de projeto multi-repositório por heurísticas de .planning/ e .git — `sdk/src/project-root/index.ts` · `findProjectRoot`
✓ Core compartilhado com perfis de modelo, segurança de worktree e emissão de erros tipados — `get-shit-done/bin/lib/core.cjs` · `ERROR_REASON`
✓ Ferramenta interna de changelog que consome fragments do changeset e gera release notes — `scripts/changeset/cli.cjs` · `cmdRender`
✓ Projeto é centrado em .claude/ e agentes Claude (gsd-executor), não em gateway de modelos genérico — `sdk/src/index.ts` · `loadAgentDefinition`

### hashicorp-forge/semgrep-rules — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MPL-2.0 (modelo: MPL-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código em linguagens detectadas; nenhum arquivo-fonte executável — `README.md` · `semgrep-rules`
✓ Arquivo de teste Terraform para condições duplicadas em IAM policy document — `terraform/aws-iam-policy-document-duplicate-conditions.tf` · `aws-iam-policy-document-duplicate-conditions`
✓ Par de teste para uso de heredoc em políticas IAM do AWS — `terraform/aws-iam-policy-heredoc-usage.tf` · `aws-iam-policy-heredoc-usage`
✓ Par de teste para uso de jsonencode em políticas IAM — `terraform/aws-iam-policy-jsonencode-usage.tf` · `aws-iam-policy-jsonencode-usage`
✓ Arquivo de teste para condições duplicadas em statements de política — `terraform/aws-iam-policy-statement-duplicate-conditions.tf` · `aws-iam-policy-statement-duplicate-conditions`
✓ Arquivo de teste para identificador inválido de módulo Terraform — `terraform/general-invalid-module-identifier.tf` · `general-invalid-module-identifier`
✗ Arquivo de metadados de propriedade do repositório — `CODEOWNERS` · `CODEOWNERS`

### hawkw/matchers — descartar

- Código: 8 arquivos, 18 KB; linguagens: rs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Define Pattern que compila a regex num DFA denso do regex-automata, com modo ancorado ou não — `src/lib.rs` · `Pattern`
✓ Matcher mantém o estado do autômato e avança byte a byte com next_state_unchecked — `src/lib.rs` · `advance`
✓ Permite testar se a saída formatada de um tipo fmt::Debug casa com o padrão sem alocar buffer — `src/lib.rs` · `debug_matches`
✓ Implementa fmt::Write para o Matcher, consumindo a string escrita byte a byte até estado morto — `src/lib.rs` · `write_str`
✓ Implementa io::Write e leitura de stream io::Read retornando bool de casamento — `src/lib.rs` · `read_matches`
✓ Método is_matched consulta o estado EOI do autômato para decidir o resultado — `src/lib.rs` · `is_matched`
✓ Reexporta BuildError do regex-automata e depende só dele; um único arquivo Rust de ~18 KB — `src/lib.rs` · `BuildError`

### hkuds/openspace — descartar

- Código: 2764 arquivos, 237 KB; linguagens: py 1074 arq., ts 160 arq., tsx 98 arq., js 8 arq., sh 6 arq.; licença detectada: MIT (modelo: MIT (com parte arena em Apache-2.0))
- Serve ao zylos: nada diretamente: é Python, voltado a benchmark de autoevolução de agentes e controle de desktop via pyautogui. As ideias (barreira de memória entre contextos, contratos de erro com código de saída, transições de batch validadas) já estão cobertas ou superadas pelas fases do plano (35.6, 34.3, 14.x).
- Já no plano: 35.6 (barreira de vazamento de memória), 34.2 (rastro/falha como contrato), 14.x (governança/evidências), 32.6 (aprendizado em segundo plano)

✓ Servidor local Flask que executa comandos validados como wrappers pyautogui, com auth bearer HMAC e bind restrito a loopback — `openspace/openspace/local_server/main.py` · `_validate_pyautogui_command`
✓ Runtime de sessão com injeção de serviços, rastreio de custo e storage de sessão para orquestração de execuções de agente — `openspace/openspace/runtime/app.py` · `OpenSpaceRuntimeState`
✓ CLI com contratos de erro tipados e códigos de saída por classe de falha (lease, provider, persistência) — `agentpilot/src/agentpilot/app/cli.py` · `_error_contract`
✓ Persistência em memória com transições de estado de batch validadas e registros imutáveis com detecção de drift — `agentpilot/src/agentpilot/persistence/memory.py` · `InMemoryDatabase`
✓ Política de memória com barreira entre contextos e ranker/summarizer de memória — `agentpilot/src/agentpilot/policy/memory/barrier.py` · `barrier`
✓ Arena RSI com CLI para lançar/resumir experimentos com workspace git e snapshots write-once — `arena/src/rsi_arena/cli.py` · `launch_command`
✓ Instalação de skills em hosts de código (Claude etc.) com comando doctor de verificação local — `agentpilot/src/agentpilot/host/cli.py` · `install_skills`

### threethan/lightninglauncher — descartar

- Código: 627 arquivos, 32 KB; linguagens: java 111 arq., py 3 arq.; licença detectada: GPL (modelo: GPL (GPL-3.0 no LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Launcher Android que classifica apps instalados em tipos PHONE/VR/TV/PANEL/SHORTCUT/WEB via PackageManager e intents Oculus — `Launcher/App/src/main/java/com/threethan/launchercore/util/App.java` · `getTypeInternal`
✓ Serviço Android que mantém views do launcher em memória para reuso entre instâncias de Activity — `Launcher/App/src/main/java/com/threethan/launcher/LauncherService.java` · `getExistingView`
✓ Core com contexto em WeakReference e thread pool compartilhado — `Launcher/App/src/main/java/com/threethan/launchercore/Core.java` · `whenReady`
✓ Script Python que varre JSONs de metadados buscando pacotes PWA (oculuspwa/horizon) — `Launcher/script/scan_pwa_apps.py` · `scan_repository`
✓ Script que extrai strings do SystemUX via adb pull e apktool — `LegacyRedirect/app/script/extract_strings.py` · `generate_all_strings`
✓ Receptor de broadcast que força refresh de pacotes quando apps mudam — `Launcher/App/src/main/java/com/threethan/launcher/PackageChangeReceiver.java` · `onReceive`
✓ Tratamento de categorias VR específicas do Meta Quest (intents com.oculus.intent.category.VR, meta com.oculus.pwa.START_URL) — `Launcher/App/src/main/java/com/threethan/launchercore/util/App.java` · `isVrApp`

### ub-mannheim/tesseract — descartar

- Código: 775 arquivos, 196 KB; linguagens: cpp 273 arq., h 250 arq., java 13 arq., sh 4 arq., py 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é um binário/biblioteca C++ externo, não um componente Rust assimilável. No máximo poderia ser invocado como ferramenta externa de OCR via linha de comando, mas o plano não prevê OCR como necessidade atual.
- Já no plano: não

✓ API principal de OCR com reconhecimento e iteradores de resultado sobre páginas, blocos e palavras — `src/api/baseapi.cpp` · `TessBaseAPI`
✓ C-API de FFI que expõe o TessBaseAPI e os renderizadores de saída a outras linguagens — `src/api/capi.cpp` · `TessBaseAPIInit4`
✓ Renderizador de saída em XML ALTO com coordenadas e confiança por palavra — `src/api/altorenderer.cpp` · `TessAltoRenderer`
✓ Renderizador de saída hOCR com baseline e atributos de linha — `src/api/hocrrenderer.cpp` · `GetHOCRText`
✓ Motor LSTM/legacy selecionável por modo de engine na linha de comando — `src/tesseract.cpp` · `stringToOEM`
✓ Detecção automática de SIMD (AVX2, AVX512, NEON, RVV) para kernels numéricos — `src/arch/simddetect.cpp` · `SIMDDetect`
✓ Detecção de orientação e escrita de script em páginas — `src/ccmain/osdetect.cpp` · `osdetect`
✓ Utilitário de desenho de exemplo sobre o ScrollView, sem relação com OCR — `src/svpaint.cpp` · `SVPaint`

### xinnan-tech/xiaozhi-esp32-server — descartar

- Código: 1666 arquivos, 31 KB; linguagens: java 317 arq., py 191 arq., vue 90 arq., js 55 arq., ts 46 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um stack de assistente de voz para ESP32 em Java/Python/Vue; os pontos de contato com o zylos (MCP, visão, memória) já estão cobertos e em outra arquitetura/licença de implementação.
- Já no plano: não

✓ Servidor Python assíncrono que sobe WebSocket e HTTP (OTA e visão) com encerramento por sinal e gerenciador de GC — `main/xiaozhi-server/app.py` · `WebSocketServer`
✓ Pipeline de áudio no navegador com codec Opus, player/recorder e captura de foto da câmera enviada como JPEG base64 para análise de visão — `main/digital-human/js/app.js` · `takePhoto`
✓ Runtime de despertar por palavra-chave com plugins registráveis (áudio e wake word) e publicador de eventos tipado via Protocol — `main/digital-human/wakeword_runtime/runtime/app.py` · `TestRuntimeApplication`
✓ API de gestão em Java Spring com camadas DAO/DTO/controller para agentes, histórico de chat e snapshots — `main/manager-api/src/main/java/xiaozhi/modules/agent/controller/AgentController.java` · `AgentController`
✓ Cliente web de MCP em JavaScript que inicializa ferramentas MCP no digital-human — `main/digital-human/js/core/mcp/tools.js` · `initMcpTools`
✓ App mobile uni-app/Vue com i18n próprio e interceptador de rotas, sem relação com cockpit Leptos — `main/manager-mobile/src/App.vue` · `usePageAuth`
✓ App web de gestão em Vue 2/Element UI com service worker e cache CDN, só painel administrativo — `main/manager-web/src/main.js` · `registerServiceWorker`

### 9aoyang/stackpilo — indisponível

repositório inexistente ou privado

### ai/ornith-1 — indisponível

repositório inexistente ou privado

### ai/rtk — indisponível

repositório inexistente ou privado

### alex-devhub/project-666 — indisponível

repositório inexistente ou privado

### alexjordandev/usefulprompts — indisponível

repositório inexistente ou privado

### ansolbini-oss/bini-zzang — indisponível

repositório inexistente ou privado

### anthropic/prompting-claude-fable-5 — indisponível

repositório inexistente ou privado

### anthropics/anthropic — indisponível

repositório inexistente ou privado

### anthropics/computer-use — indisponível

repositório inexistente ou privado

### anthropics/understand-anything — indisponível

repositório inexistente ou privado

### avencores/goida-vpn-configs — indisponível

repositório inexistente ou privado

### berriai/self-impro — indisponível

repositório inexistente ou privado

### binary-cats/laravel-webhooks — indisponível

repositório inexistente ou privado

### boris-cherny/claude-code — indisponível

repositório inexistente ou privado

### bwbernardweston18/nemovideo-ai-video-tools — indisponível

repositório inexistente ou privado

### centerforaisafety/helm — indisponível

repositório inexistente ou privado

### colwill/axon — indisponível

repositório inexistente ou privado

### cosmos/cosmos-legacy — indisponível

repositório inexistente ou privado

### curiosityarc/modo — indisponível

repositório inexistente ou privado

### dev/repowise — indisponível

repositório inexistente ou privado

### dolfrin/sentinel-kb — indisponível

repositório inexistente ou privado

### dot-app/onyx — indisponível

repositório inexistente ou privado

### drfiya/semantic-cluster-engine — indisponível

repositório inexistente ou privado

### efymax/hedgie-wealth-view — indisponível

repositório inexistente ou privado

### ejlee-0924/jelly-pet — indisponível

repositório inexistente ou privado

### emiller-dev/qrpinger — indisponível

repositório inexistente ou privado

### filipwie108/github-666 — indisponível

repositório inexistente ou privado

### fireflysentinel/namejam — indisponível

repositório inexistente ou privado

### foo/bar — indisponível

repositório inexistente ou privado

### gigagookbob/plansmith — indisponível

repositório inexistente ou privado

### henriquebastos/visual-explainer — indisponível

repositório inexistente ou privado

### hir4ta/mumei — indisponível

repositório inexistente ou privado

### hirokitanaka/meal-tracker — indisponível

repositório inexistente ou privado

### hq/snapotter — indisponível

repositório inexistente ou privado

### mentatalbans/hyperclaw — indisponível

repositório inexistente ou privado
