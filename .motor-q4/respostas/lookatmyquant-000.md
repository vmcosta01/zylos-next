<!-- modelo: claude-opus-5-5 -->
**Aviso:** o trecho colado é README/marketing, não código. Não há implementação, só CLI e dois imports. Dá para extrair *design*, não *comportamento*.**1. O que ele faz (só pelos identificadores)**
- CLI: `lamq download|run|bench|serve`; `MLXRuntime`/`CUDARuntime` (`runtime_mlx.deepseek_v41`, `runtime_cuda.deepseek_v41`), `model.stream_generate()`.
- Flags que revelam a arquitetura: `--router-mode stock|balanced|fast`, `--memory-preset 0.6gb…all`, `--global-kv auto|k2v1|k2v1_disk`, `--prefill-chunk`, `--cache-mb`, `--hot-fraction`, `--head-topk`, `--cpu-cold-compute`, `--engram fp4`, `--drafter rtr2`.
- Arquivos: `manifest.json["ple_table_repo"]`, `.safetensors`, `steering.safetensors`, `accuracy_quant.py`, `qad_spine`.

**2. Métodos declarados (não auditáveis)**
- Compilador mede KL por peça e aloca bits sob orçamento de bytes: RCO de 3 estágios, alocação exata por byte, Fisher information por linha, Hadamard aleatório em blocos de 128, trellis 3-bit (`rtr3`), calibração com trace de raciocínio (dígitos 10×), QAD "zero-byte" 160 passos + QAT 640 micro-steps.
- Qualidade: KL em nats vs. teacher BF16, top-1 agreement, WikiText-2 PPL, holdout de 1.206/1.419 itens, PopQA/SimpleQA, AIME/GPQA/LiveCodeBench.
- Formato: safetensors + manifesto + tabela n-gram avulsa; sem GGUF.
**3. CPU vs GPU**
- CPU/SSD: streaming de experts frios e da embedding via `os.pread`, LRU de experts frios (256 MB), `--cpu-cold-compute`, KV em disco.
- GPU: kernels de decode (`Machete/Marlin`, SM90), NVFP4 nativo, "Metal 4 hardware 4-bit", MTP. Tudo otimizado para Apple/H100/A10G/5090.**4. Números que aparecem**
- Qwen4-35B-A3B: 69,06 GB de pesos; tiers 3,5 / 5,3 / 11,8 / 14,0 / 18,6 GB; compacto 19,93–26,49 GB em disco; 1.956 hot experts em 4,59 GB (5,3) vs. 644 em 2,79 GB (3,5).
- Split 3,5 GB: 9,8–13,2 tok/s no M5 Max, **2,4–3,7 tok/s no H100** — split derruba desempenho em GPU rápida.- Turbo4: 368,9 e 1.175,7 tok/s; Qwen3.8-27B: 7,2 GB a 2,1 bpw, 401/540 vs. 348 da base.

**5. Zylos**
- **Copiar:** o padrão "residente = denso + head + experts quentes; frio = SSD via pread" com LRU e `--hot-fraction`; orçamento de bytes por peça com alocação exata; prefill em chunks de 512–2048; protocolo de avaliação (KL vs. teacher + holdout de dezenas de itens + agregação de próximo-token), não só PPL; offload de compute para CPU quando falta VRAM.
- **Não serve:** NVFP4 (só Blackwell), Machete (SM89/90), Metal (Apple), MTP `rtr3`, tabelas Engram de 203 GB, Sovereign/QAT. Na sua máquina (~30 GB somando 6 GB VRAM + 23,7 GB RAM), 56,8 B a 4 bits dá ~28 GB de pesos: não sobra KV. Espere

⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-opus-5-5 via GhostCLI · entrada 9585 / saída 3000 tokens
