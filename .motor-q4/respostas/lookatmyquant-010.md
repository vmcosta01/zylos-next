<!-- modelo: claude-opus-5-5 -->
## 1. O que o código faz de verdade
É **orquestrador**, não o quantizador. Quatro subcomandos (`build-control`, `prepare-rows`, `build-rows`, `pack`) que espelham `quantize.py` via `subprocess.run`, com duas armas idênticas (B0 = controle, R1 = tratamento) diferindo só no plano de bits.
- `read_control_manifest()`: valida o artefato B0 (formato, `weights.bin`, sha256 de assets, recusa arquivo não declarado, checa que o header é a representação canônica do serializador).
- `row_plan_problem()`: monta o problema — grupos de linhas (`make_row_groups`), bytes fixos, e callback `artifact_size()` **exato** antes de quantizar.
- `prepare_row_plan()`: chama `allocate()` para dar 1–4 bits por grupo minimizando distorção sob teto de bytes; grava plano + receipt com hashes.- `pack_codes()`: recarrega o modelo FP32 na CPU, exporta códigos + estado denso, e **falha** (`RuntimeError`) se o tamanho violar o contrato.

## 2. Algoritmos, formatos, métricas
Trellis por linha (`state_bits=12`, `start_state=0`, `--trellis-rows 16,8`), QEP `--cross-alpha 0.5`, calibração 64×2048 em matemática com `--token-weights digits --token-floor 0.1`, `--dtype float32`, `--seed 1`. **Não há KL, nem holdout, nem perplexity**: `--skip-eval` e o próprio recibo declara *"4^-bits proxy; not measured model accuracy"*. Formato: diretório `artifact.json` + `weights.bin` + assets nomeados, com receipt em JSON. Velocidade: só `time.perf_counter()`; nenhum throughput.

## 3. CPU vs GPU
Tudo neste arquivo é CPU (sha256 em blocos de 8 MiB, IO, JSON, modelo FP32 em CPU). GPU é implícita e invisível dentro de `quantize.py`.

## 4. Números concretos
Qwen3.5-**4B** a **1,2 GB**; bits {1,2,3,4} com distorção `4^-bits`; B0 sobe/desce **1/8 (0,125)** das linhas; ctx 512; α=0,5; seeds 1; timeout opcional.
## 5. Para o zylos
**Copiar:**
- **Contrato de bytes congelado**: calcular o tamanho exato *antes* de quantizar e abortar se estourar. Crucial com 6 GB de VRAM.
- **Recibos com sha256** de manifesto, plano, calibração e código-fonte; `FileExistsError` para não sobrescrever experimento; braços A/B isolados em subprocesso.- **Separação bytes-fixos vs alocáveis** (router, norms, embeddings intocados) — encaixa perfeitamente em MoE: aloque bits por especialista/frequência de ativação.
- **Distorção `4^-b` sob orçamento de bytes**: fórmula ruim mas o *esqueleto* (minimizar soma com orçamento duro) é reusável.**Não serve:**
- `load_original_model(FP32)`: 56,8 B em FP32 ≈ 227 GB — impossível em 23,7 GB. Precisa mmap/por-camada.
- Sem métrica real: você quer "melhorar o modelo"; é obrigatório adicionar KL/perplexity em holdout, senão só otimiza proxy.- Trellis 16,8 + state 12: caro no decode; seu gargalo é banda SSD→RAM→VRAM, e este arquivo **não trata tiering, prefetch nem pinning** — que é o problema central do zylos.
- Escala/caminhos hardcoded (`/root/.cache`), ctx 512, seed 1.

— claude-opus-5-5 via GhostCLI · entrada 4309 / saída 2266 tokens
