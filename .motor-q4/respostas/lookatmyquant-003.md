<!-- modelo: claude-fable-5.2 -->
## 1. O que este trecho faz de verdade
É **infraestrutura e créditos**, não o núcleo de quantização. O que aparece: suíte de testes (`runtime_mlx/test_server.py`, `test_sentinel.py`, `test_trellis.py`, `runtime_cuda/test_k2v1.py`, xcodebuild Swift), a omissão de pesos/benchmarks, e duas tabelas de ideias importadas (Kintsugi e aci-cpp). O algoritmo real está em arquivos **citados por nome, mas não incluídos**: `compiler.py measure`, `compiler.py allocate`, `quantize.py`, formato `lamq.json`. Nenhuma fórmula é dada.

## 2. Algoritmos: o que dá para inferir
- **Calibração por Hessiano por expert**, com flag `--dense-expert-h`: cada expert vê *todos* os tokens de calibração, não só os roteados para ele. Esse é o insight mais valioso e o único mecanicamente descritivo.
- **Medida de qualidade**: KL divergência, mas **estratificada por classe** (`--per-class`: prose, código, tools, agentic, raciocínio, multilíngue) e com dado renderizado no chat template (`--data templated`). Alocação limitada pela **pior classe**, não pela média (`--max-class-ratio`, `--class-weights`).
- **Holdout**: recall de fato/cópia de código com margem *teacher-forced* (item distante vs. item próximo) — bom teste de long-context.
- **Sem QAT, sem distilação, sem update de peso.** "Melhorar" aqui = realocar bits e melhorar o dado de calibração.
- Velocidade: nenhum número de tok/s de inferência; só speedups de prefill.
## 3. CPU vs GPU
Testes de CLI/servidor/parse rodam em CPU e sem pesos. Kernel CUDA (`K2V1`), `runtime_cuda/` e oráculos de checkpoint **pedem GPU NVIDIA + pesos packed**. O grosso do runtime é **MLX/Metal (Apple)** — irrelevante para o seu alvo. KV em *pinned host memory* (`LAMQ_CUDA_KV_VRAM_CELLS`) é CPU↔GPU, aplicável.

## 4. Números concretos
Build Inkling-2-Mini de **8,9 GB**; KL global empatado, **−25% prose**, **+29% código**, **+35% tool calls**, **+83% agentic**, **+74% reasoning**; referência de **1,6 GB** de tensores; prefill **16–37%** mais rápido (256–2048 tokens); split de atenção **32/64-way**. Tudo medido em M5 Max/M4/M1 — não extrapolável.

## 5. Para o zylos
**Copiar (ideia/protocolo):**
1. `--dense-expert-h` — Qwen4-35B-A3B é MoE; sem isso, os ~32 GB de experts em 4,5 bits (~56,8 B × ~0,55 B/parâmetro) ficam mal calibrados.
2. Calibração **no template de chat** + **KL por classe** + restrição `max-class-ratio` no `allocate`. Barato e decisivo.
3. **Tiering de KV**: sliding window em FP16 na VRAM (6 GB), global em `q8_0`/`q4_0`, células excedentes em RAM pinned — mapeia 1:1 para VRAM→RAM→NVMe.
4. `--prompt-cache-dir` para retomar chats sem re-prefill.

**Não serve:** Swift/Metal/threadgroup, browser tests, translation de API Claude/Codex, repeat guard, e todos os números (hardware Apple). Faltam exatamente o que você precisa: **offload de pesos expert-by-expert para NVMe com prefetch** e orçamento de banda do SSD — esse trecho não trata.

— claude-fable-5.2 via GhostCLI · entrada 1875 / saída 2321 tokens
