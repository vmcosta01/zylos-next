# Notas da leitura de código (GhostCLI), 17/12/2026

- llama.cpp (Opus): Windows tem mmap (MapViewOfFile+PrefetchVirtualMemory), direct I/O (FILE_FLAG_NO_BUFFERING), mlock (VirtualLock). `-cmoe`/`-ncmoe N` mandam tensores de experts (regex ffn_*_exps) para a RAM; `-ot` override; `--load-mode direct_io`; `common_fit_params` reparte RAM/VRAM. `moe_cache_size` só no parser (sem política de cache quente). Sem previsor de experts; prefetch só WILLNEED.
- mistral.rs (Fable): Rust/candle; MoEExperts com 4 backends (fused, cutile, cutlass, gather), ISQ e pré-quantizado; mapeamento por CAMADA, não por expert; sem streaming de SSD, sem cache/previsão; roteador fora de MoEExperts (dá para injetar topk). Referência de design, não base pronta.
- llama-moe-cache/FATE (Sonnet): cache de experts em VRAM em slots + previsão zero-shot sem treino (camada N prevê N+1; token anterior prevê atual); LRU global. Afirma 1,91x em Qwen3-30B-A3B (4070 Ti 12 GB, 99,5% acerto), mas relatório interno mostra Mixtral 5,6x MAIS LENTO quando o conjunto ativo não cabe. Lição: slots por camada, pular cache no prefill, memória pinada. AGPLv3 (só ideias).
- BigMoeOnEdge (GPTAstra): C++ sobre a API do llama.cpp; 3 níveis VRAM→RAM→flash lido no lugar; `--auto` mede a máquina e escolhe config; especulativo (mtp, ngram, drafter); flags de previsão (--prefetch, --route-ahead, --expert-substitute, --drop-cold-experts) só em docs no pacote. Números do README: Qwen3.6-35B-A3B 5-6 tok/s em Android 12 GB; laptop Windows 16 GB = 5 tok/s; RTX 3060 12 GB + Qwen4-35B-A3B (29 GB) = 55 tok/s; servidor OpenAI/Anthropic. Apache.
- ninfer (Fable): C++/CUDA para Qwen 27B/35B-A3B/Qwen4-35B-A3B em NVFP4/FP8/Q4; alvo RTX 5090 e DGX Spark (sm_120/121); só Linux; offload só CPU; sem SSD nem previsor. Números: Qwen4-35B-A3B 251 tok/s (C=1) e 1.672 tok/s (C=32 com DFlash2) num DGX Spark. Nada para 3050.
- Laya (GPTAstra): runtime de DECISÕES tipadas (encoder bidirecional + cabeça), não previsor de experts; roteia entre checkpoints; tem crate Rust `laya-onnx` (ort, cuda/directml); banking77 87,5%, ECE 0,028; abstain/prediction_set; Apache. Serve ao decisor do zylos (F modelos de decisão), não ao MoE.
- Soup (relatório próprio): oficina de treino Python, classificador, LoRA, GGUF q8_0, `soup edit` (ROME/MEMIT), `steer`, `shrink`, MoLE.

## Lyra (luka0x12/Lyra) — Opus
- GPT denso 326M treinado numa só RTX 3060 Ti (~178 h). Código Apache, pesos CC-BY-NC (não comercial).
- NÃO é preditor de experts nem modelo de decisão. Copiar: pipeline de dados/treino barato (ideias), não os pesos.

## TensorFold (ashhart/TensorFold) — Sonnet
- Motor em Zig (Metal/CUDA/HIP), kernels MoE fundidos no decode, drafter DFlash2, roteador LRU em nível de modelo.
- Sem camadas SSD/RAM/VRAM nem pré-busca; alegação "2–3x" não encontrada no código. Descartar como base; ideia de kernels fundidos só de referência.

## rabbit (ferrumox/rabbit) — GPTAstra
- Rust, só CPU. Experts lidos do disco sob demanda, LRU por camada + camada fixa (pinned), io_uring no Linux / pread no resto; MXFP4/int4/int8. 2,4T parâmetros a 0,21 tok/s.
- MIT/Apache. Copiar: ExpertNaming, pin_candidates preguiçoso, limite de RAM (clamp). Não serve de base (sem GPU).

## colibri (JustVugg/colibri) — Fable (pacote só com docs + build.rs)
- Tauri v2 que sobe `coli start` + UI Python local; densos (atenção/experts compartilhados) em RAM, experts roteados no SSD + cache que aprende com `.coli_usage`; espelhar o modelo em 2+ discos paraleliza leitura (Kimi 0,256→0,430 tok/s).
- `model_fit.py`: estimativa bytes/token ÷ banda do disco + custo por camada (copiar para o planejador). `expert_atlas`: mede especialistas e valida leave-one-prompt-out; alerta: top-p esconde 38% dos experts e rascunhos MTP contaminam as contagens.
- UI segura: só loopback, checa Host/Origin, corpo máx. 4 MiB. Licença não encontrada no pacote. Veredito: copiar ideias. (Uma frase da resposta sobre "experts de Fable" é alucinação, ignorar.)

## lucebox (Luce-Org, optimizations/) — Opus (docs + resultados, código de servidor fora do pacote)
- Spark: experts quentes/frios por calibração + LRU de slots livres; erro em frio 36%→6,6%→~0. Preditor de experts medido: teto ~53% recall@8 (MLP ≈ ridge) → não contar com pré-busca confiável só por predição.
- KVFlash: KV paginado em blocos de 64 tokens, page_out/page_in exatos, reseleção por pontuação QK sem drafter (~0,2 s).
- Corpus "dourado" (50 prompts × 32 tokens) como portão de paridade ao trocar kernels — copiar. `/memory/release|/load` para devolver a GPU (bom contra tela azul).
- Apache 2.0; testado só em 24 GB. Veredito: copiar ideias.

## MFlashKV (MiniMax) — GPTAstra
- Módulo de kernel Linux que toma o NVMe e deixa a GPU emitir leituras direto (filas/doorbells); LRU puro na GPU (`lru/cuda/lru.cu`).
- Copiar: pré-busca em duas ondas (pedir experts da próxima camada enquanto calcula a atual), prioridade da pré-busca sobre leitura reativa, status por pedido (falha degrada, não derruba).
- MIT (+GPL no módulo); NÃO roda no Windows. Veredito: só ideias.

## DFlash (z-lab) — Sonnet
- Drafter pequeno condicionado a estados ocultos do modelo-alvo, gera bloco em paralelo, verificação em 1 passada, amostragem por rejeição exata; DFlash2 com conv dinâmica e seletor de candidatos; rollback de estado (GDN).
- Ideias: comprimento de aceitação como medidor de confiança (baixo → escalar para modelo maior); usar a previsão de tokens para janela de pré-busca de experts.
- Licença não achada no pacote; 6 GB não cabe alvo+drafter na GPU. Veredito: copiar ideias.

## ktransformers — Opus
- kt-kernel: kernels MoE em CPU (LLAMAFILE/AVX2, AMX int4/int8), `KTMoEWrapper.submit_forward/sync_forward` (CPU e GPU em paralelo), experts quentes fixos na GPU (`--kt-num-gpu-experts`), adiamento de experts por token; prefix cache GPU→CPU→disco; patch MXFP4. Preditor dinâmico: não encontrado.
- Ideias zylos: detectar variante de CPU em tempo de execução e cair para caminho seguro (bom contra tela azul); regras declarativas de injeção (YAML match/replace) para mapear camadas → dispositivo.
- Licença não achada no pacote; só Linux. Veredito: copiar ideias.

## PowerInfer (SmallThinker moe_sparse_pipeline) — Fable (resposta cortada)
- `Pipeline::build_tasks` ordena experts por frequência e monta DAG preprocess→gate/up→down→reduce; falta de cache vira tarefa pendente; `Pipeline::prefetch` com `cache.async_fetch/lru_promote` e teto `max_n_prefetch`. Pesos dos experts em disco ("expert bundle"), RAM só como cache LRU (MAX_N_CACHED). Q4_0 up/down, Q8_0 gate.
- Copiar: agendamento por DAG que esconde a espera do disco, empacotar cada expert contíguo no arquivo.

## vllm speculators — GPTAstra
- Treina drafters (EAGLE3, DFlash, DFlash2, MTP etc.) a partir do config do modelo verificador; vocabulário podado por frequência (d2t/t2d) reduz custo de logits; verificação adaptativa.
- Ideias: config com origem rastreada (flag > yaml > padrão); demo A/B lado a lado para o banco de medições. Apache 2.0, Linux/macOS. Treinar drafter = fora do PC (nuvem).

## moe-autopilot (JigSawPT) — Sonnet
- Planejador de `--n-cpu-moe` por banda (RAM ~42 GB/s vs VRAM ~1 TB/s), hot-list por camada a partir das contagens do imatrix, sondas de "penhasco de VRAM", A/B espelhado. Código C++ do split está num fork externo.
- Resultado útil: prefill −9,9%; só compensa quando saída é longa (razão prompt:saída < ~2,3) → agentes com contexto longo perdem. Higiene de medição (aquecimento descartado, cache_prompt=false, teto de VRAM WDDM). Portão determinístico para escolher modelo de decisão.
- Licença não achada; roda no Windows. Veredito: copiar ideias + método de medição.

## llmfit (AlexsJones) — Opus
- Rust, MIT, roda no Windows (winget). `llmfit-core/src/plan.rs`: `estimate_model_plan_with_config` calcula 3 caminhos (GPU / CPU+offload / só CPU) e tok/s pela banda; MoE usa parâmetros ATIVOS; desconta embeddings da VRAM; `compute_kv_alternatives` (FP16/FP8/Q8/Q4/TurboQuant).
- Ideias: oráculo "cabe ou não cabe" no cockpit antes de baixar/carregar modelo; `bench` local substitui estimativa por medição. Veredito: dependência leve (crate) para planejamento + copiar fórmulas.

## halogen-flash-server (peonist-ai) — Fable (só docs, binário fechado)
- Repack GGUF sem perda para layout próprio; pesos em cache de arquivo + mlock; pool de KV reservado; LRU de sessões; watchdog que distingue travamento de lentidão; gate de confiança do MTP.
- Ferramentas de checkpoint: verify/inspect/ppl (KL + piores N)/niah → copiar como portão de qualidade de quantização. Classificador com `max_tokens:1` + logprobs = jeito barato de modelo de decisão.
- AMD Strix Halo + Linux; licença não achada. Veredito: só ideias.

## turboquant-kv (hackimov) — GPTAstra
- KV comprimido (PolarQuant + QJL) para HF/vLLM/llama.cpp; páginas uint8 de tamanho fixo + arquivo lateral `.tqmeta` legível sem PyTorch; anexa KV novo sem recodificar tudo.
- Copiar layout paginado + sidecar em Rust; caminho de descompressão na CPU por padrão (GPU opcional). Licença provável Apache (cabeçalhos). Veredito: copiar ideias.

## ninfer-windows (natpate) — Sonnet
- Porta Windows (MSVC) do ninfer; kernels CUDA de prefill MoE: roteador em MMA, top-8 por warp, prefix-sum por expert, gate/up Q4 e down Q5/Q6 decodificados dentro do kernel; sonda de banda de memória.
- Exige RTX 5090 (sm_120a) e formato `.ninfer`. Ideias: agrupar tokens por expert, decidir rota no device, medir banda antes de otimizar; harness de eval com retomada e redação de segredos. Veredito: só ideias.

## basalt (jesdga95) — Opus
- C++/CUDA, MIT, só Blackwell (sm_120). `FileExpertSource` (expert_source.hpp): mapeia a seção de experts do arquivo, cache complementar fixado em RAM com teto de 45% da RAM (`pinned_arena_roof`), troca de experts sem reler arquivo, fixação em fatias de ~1 GiB, `advise_pairs/prefetch`; pré-busca `ahead_n/guess_for` no prefill; `--route-prior` (viés de roteamento sem mexer nos pesos); expert compartilhado separado; métricas KLD para validar 4 bits.
- O mais próximo do que queremos (tiering + previsão). Não roda na 3050. Veredito: copiar ideias (principal referência de design do tiering).

## strata (niko1221) — Fable
- Lançador Python do motor hy4-flash: ajusta contexto 128K→8K até caber, reserva de VRAM medida, detecta recursos do executável por mmap sem iniciar CUDA, defaults medidos por (backend, placa) com proveniência, pinning de downloads por SHA-256; `drafting.py` escolhe DFlash2/MTP/off e `CONF_STEPS` liga slots do cache de experts à confiança do rascunho; `CPU_SPLIT=auto`, `--resident-experts`.
- MIT, instalador Windows. Veredito: copiar padrões (tabela medida por placa, SHA-256, auto-ajuste de contexto).

## magnitude (magnitudedev, "Seismic") — GPTAstra
- `streaming/resolve.hpp`: decide por passo de onde vem cada expert (mapear/staging/gravar), `streaming_assign` escolhe GPU vs CPU pelo menor tempo total (pesos em ns); anel de slots com detecção de violação; poller único com CAS; `routed/mod.rs` (Rust!) com split de experts e gancho para forçar rotas (depuração).
- Apache 2.0, Windows com CUDA ou Vulkan (Vulkan sem barreiras = opção mais suave para a GPU). Veredito: copiar ideias; o código Rust de roteamento é a referência mais próxima da nossa linguagem.

## songe (sous-labs) — Sonnet
- Python: experts empacotados NVFP4/MXFP8 desquantizados só dentro do matmul, staging de 1 camada, RAM fixada real, tabela n-gram em memmap, LoRA só na atenção; proxy OpenAI que aprende das conversas.
- Ideias zylos: portão "publica só se melhorou" + `undo`; `distill` noturno com orçamento e redação de segredos; `#nolearn` / cabeçalho para conversas sensíveis não entrarem no treino. Apache-2.0; GPU só testada em Linux. Veredito: copiar ideias (gate+undo+nolearn).

## lavalight (fabwaseem) — Opus
- Instalador/CLI/Tauri em Rust do motor Basalt (só Blackwell; aborta na 3050). MIT.
- Copiar: `http.rs::download` (blocos 8 MiB, retomada por Range, backoff, SHA-256), `doctor.rs` (checagem + conserto sugerido → painel de saúde), `release.rs` (assinatura minisign + chave fixada), `config.rs` (gravação atômica tmp+rename), `proc.rs::hide_window`, `progress.rs` (eventos de progresso p/ cockpit), bench tok/s e TTFT.

## openset-llm (opensetlabs) — Fable
- CPU-only Linux (ternário). `kernels/kvq.h`: KV 4/5/6 bits com Hadamard + níveis Lloyd-Max; `graft_mtp.py` enxerta cabeça MTP no GGUF com publicação atômica.
- Bench muito bom: replay de sessões de agente medindo reaproveitamento de prefixo (LCP), pico de RAM, multi-stream byte-idêntico; análise com bootstrap da mediana + McNemar + marca regressão >2% → copiar como portão estatístico. MIT.

## atomic-chat (atomicbot-ai) — GPTAstra
- App Tauri (TS + plugin llama.cpp): registro alvo→drafter DFlash (já tem Qwen3.6-35B-A3B), `estimateFit/pickDownloadQuant` (desce a quantização até caber), agrupamento de shards GGUF, ignora arquivos que não são pesos (imatrix, cabeça de rascunho), sondagem de suporte via `llama-server -h` antes de habilitar recurso.
- Licença não achada no pacote. Veredito: copiar ideias (escolha automática de quantização, sondar antes de ligar).

## EvoGM (JiangTao97) — Sonnet
- `fusion_bench/method/evogm.py`: busca evolutiva de coeficientes de fusão (task arithmetic) entre 10 LoRAs; geradores MLP aprendem a levar perdedores→vencedores; salva só os coeficientes em JSON; avaliação paralela com spawn + memória compartilhada, fallback sequencial.
- Sem LICENSE → só ideias. Serve para (c): fundir adaptadores mantendo qualidade, guardando só coeficientes.

## text-to-lora (SakanaAI) — Opus (núcleo hyper_modulator ausente do pacote)
- Descrição em texto → embedding (gte-large) → hiper-rede gera LoRA r=8 na hora; webui troca adaptador em tempo de execução com cache; utilitários de formato LoRA (B@A pré-multiplicado); harness de avaliação (escolha, binária, GSM8K).
- Ideia: criar adaptador novo de ponto de decisão a partir de uma frase; roteador por embedding na CPU. Sem licença no pacote, Linux. Veredito: só ideias.

## mlx (ml-explore) — Fable
- `gguf.cpp` valida offset/tamanho de cada tensor antes de mapear ("download incompleto ou arquivo corrompido"); `gather_qmm`/`quantized_matmul` fazem MoE sem desquantizar; streams por thread (RAII).
- Apple-first; CUDA existe mas Windows não. Veredito: copiar validação de shards e o desenho de matmul quantizado com gather.

## ninfer-v100 (geoffwatts) — GPTAstra
- Porte para V100 (sm_70) com kernels SIMT equivalentes ao MMA; "peso estacionário" (lê o expert por blocos em vez de por token) mede 425→728 GB/s; job-list no device; troca de caminho acima de ~3,5 jobs/token; presets medidos publicados fora do build.
- Ideia: GPUs mais fracas pedem kernels alternativos com mesma semântica + teste de paridade. Apache 2.0, Linux. Veredito: só ideias.
