<!-- modelo: claude-opus-5-5 -->
## compiler.py (parte 3) — leitura honesta
**1) O que o código faz de verdade.** São dois geradores de plano e um despachante. `uniform(args)` monta um JSON de plano (`plan["linears"]`, `plan["experts"]`, `plan["embed"]`, `plan["kv"]`, `plan["target"]`) por uma de duas rotas: a partir de uma medição (`--sens`, via `load_sens`, reaproveitando `meta["model"]`, `meta["trellis fit"]`, `meta["embed buckets"]`) ou a partir de `config.json` (`cfg.get("text_config", cfg)`, `rq.STAGES[blk]`, `rq.embedding_buckets(cfg["vocab_size"])`), tratando Qwen3.5 híbrido (`layer_types`, `linear_attention` → `linear_attn`). `shuffle(args)` permuta programas entre matrizes do mesmo "role" (`name.split(".",1)[1]`) com `random.Random(seed)` e faz `plan.pop("predicted kl")` — invalida previsão antiga. `main()` só faz argparse. **A matemática de quantização não está aqui**: `measure` e `allocate` vêm de outras partes.**2) Quantização/calibração/formato/métrica/velocidade.** Nenhum algoritmo, nenhum KL calculado, nenhum timing. O que existe é a *superfície do protocolo*, visível nas flags: `--method {quant,noise}` (LDLQ-shaped noise), `--data {wikitext,mix,math,templated}`, `--per-class` (`dkl_by_class`), `--floor-option lm8`, `--fix-routing`, `--expert-buckets`, `--embed-order {freq,sfisher-mix,sfisher}`, `--trellis-fit {lloyd,ema}`, `--target-override '{"ctx": 8192}'`, `--max-class-ratio` (Lagrangiano minimax). Formato de artefato: JSON indentado, um por etapa (measure → allocate → plan → runtime). Velocidade: nada.

**3) CPU vs GPU.** Neste trecho, tudo é CPU trivial (parse, JSON, shuffle). Colocação de device só existiria em `measure`/`allocate`; **não posso afirmar nada sobre isso a partir deste código**.

**4) Números concretos.** `--calib 64` × `--calib-len 512`; `--windows 16`; `--kl-batch 8`; `--chunk 8`; `--bits 3.0` default; `--target` default `"disk"`; `--match` baseline `linear=tr3, embed=fp16, kv=16`; expert buckets default `1/8, 1/8, 1/4, 1/2`; `--max-class-ratio` ex. `1.25`; `--digit-weight 1.0`; `--ple-damp 0.0`; modelo default `SmolLM2-360M`; caminho hardcoded `/root/.cache/huggingface/retrain/math_long_q35.pt`; Qwen3.5 "three DeltaNet layers to one attention".
**5) Para o zylos — copiar vs. não usar.**

- **Copiar a ideia de plano como artefato**: separar *medição* → *orçamento* → *plano declarativo* que o runtime consome. É a única forma de tiering SSD+RAM+VRAM ser auditável e reproduzível em Rust.
- **Copiar `--target "disk"` com orçamento em bits/peso + `ctx`**: é exatamente a contabilidade que o zylos precisa (peso vem do NVMe; KV/ctx consome RAM).
- **Copiar `--floor` (opção quase-exata por camada) como baseline**: dá um piso por camada e evita gastar bits em matrizes que já são baratas.
- **Copiar `--fix-routing`**: medição de MoE sem fixar o roteamento mente; com 3B ativos de 56,8B isso é decisivo.
- **Copiar `plan.pop("predicted kl")`** e `shuffle` com seed: invalidação explícita + barreira de robustez.
- **Não usar `uniform()` como estratégia**: um programa único em tudo contradiz um MoE heterogêneo; use buckets de uso de experts.
- **Não usar**: defaults hardcoded (HF cache, `/root/.cache`, SmolLM2-360M), e o fato de a única métrica ser KL em holdout — não há métrica de latência, de "não travar o PC" nem de VRAM (6 GB), que é a restrição real do alvo.

Em resumo: este trecho é infraestrutura; o valor para o zylos está no vocabulário do protocolo, não em código copiável.

— claude-opus-5-5 via GhostCLI · entrada 3019 / saída 2486 tokens
