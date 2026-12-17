<!-- modelo: claude-fable-5.2 -->
## math_calibration.py — leitura do código

**1. O que faz de verdade**
Não quantiza nada. É gerador de **corpus de calibração**: lê `EleutherAI/hendrycks_math` em parquet (`math_questions`), embaralha com `random.Random(0)`, corta o slice `[skip : skip+problems]`, monta prompts com `ask()` (chat template, "reason step by step", `\boxed{}`, `enable_thinking=False`), roda `solved()` com `generate(..., do_sample=False)` e converte o texto num tensor flat de janelas fixas `view(-1, T)`, salvo em `.pt` para `quantize.py --math-cache`. As janelas incluem o prompt (o `keep = row[pads:]` não remove o prompt — é intencional, diz o docstring).**2. Algoritmos**
Zero quantização, zero KL, zero holdout metric. Só: decodificação gulosa determinística, chunking fixo de T tokens, shuffle com seed 0 e uma **separação implícita de holdout** via `--skip 4096` (problemas nunca vistos pela calibração). Não há Hessian, segundo momento, clip search nem alocação de bits — isso está todo no `quantize.py` ausente. Este arquivo é *apenas insumo*.
**3. CPU vs GPU**
Praticamente tudo pede GPU: modelo carregado em `torch.float32` e `.to(DEV)`, geração com batch 64 e KV cache. Só parquet, shuffle, fatiamento e `torch.save` são CPU. Não há `device_map="auto"`, offload ni shard.

**4. Números**
Defaults: `--problems 384`, `--skip 4096`, `--max-new 2048`, `--len 2048`, `--batch 64`, seed 0, fp32. Corpus ≈ 384 × 2048 ≈ **0,78 M de tokens**, ~384 janelas, arquivo de poucos MB. (Assinatura de `solved` tem `max_new=384`, sobrescrito pelo CLI.)

**5. O que o zylos copia / não copia**

*Copia (ideias boas e baratas):*
- **Calibrar com a saída do próprio modelo**, não com texto bruto: erro de quantização acumula em cadeias longas de raciocínio; o corpus in-distribution corrige isso.
- **Protocolo reprodutível**: mesmo template, thinking off, guloso, seed fixo → corpus bit-a-bit repetível entre máquinas.
- **`--skip` para holdout**: separar calibração de avaliação.
- **Formato**: tensor flat de janelas T=2048 é trivialmente mmap-ável em Rust (basta trocar `torch.save` por `#[repr(C)]` + header).*Não serve:*
- **Exige o modelo original em fp32**: 56,8 B × 4 B ≈ 227 GB. No alvo (23,7 GB RAM + 6 GB VRAM) é impossível, e há ovo-e-galinha — você só consegue gerar *depois* de quantizar.
- Python/transformers: fora do stack Rust (portar para candle ou gerar fora e enviar o `.bin`).
- MATH é domínio estreito; para modelo geral use mistura (texto/code/chat) ou o erro fica enviesado.
- Janelas com prompt diluem o peso dos tokens de raciocínio.

*Recomendação:* gere o corpus uma vez fora do alvo, embarque ~64 janelas de 2048 tokens e use-as para busca de escalas/clip por camada com **erro de reconstrução** como proxy (KL exigiria o professor fp, indisponível).

— claude-fable-5.2 via GhostCLI · entrada 1451 / saída 2649 tokens
