<!-- modelo: claude-opus-5-5 -->
**Nota:** esta parte (1/3) traz só repos GitHub — não há posts do r/LocalLLaMA/HN. A "prática" abaixo vem dos auto‑reportes dos repos e do case study do `DJLougen/reap-eval`.

## 1) Técnicas com números
- **REAP** (paper arXiv 2510.13999; port `0xSero/reap-mlx`): score = Σ(activation_norm × router_weight)/tokens. Calibração do paper: ≤110B → 1.024 amostras empacotadas a 2.048 tokens; ≥110B → 12.228 amostras/16.384. Domínio domina: código calibrado em `c4` degrada, `evol-codealpaca` preserva (reap-mlx).
- **20% podado:** `mtecnic/...Qwen3-Coder-Next-REAP-AWQ` 512→410/layer, AWQ W4A16 g=32, 4 datasets somados, super‑expertos protegidos, `mlp.gate` e `shared_expert_gate` em precisão cheia.
- **15% podado:** `rene98c/qwen3.5-reap-15` 512→436, 807→678 GB, pass 81%→84% (118 runs), saliency removido 5,09%.
- **Corte médio:** `FangZhangTNS/...V2` 512→256/192, experts 20,47–30,47 GiB; em 48G+16G: 48,7–78,4 tok/s decode e 2.011–2.434 tok/s prefill 4K; sem poda, 32 GB com swap em SSD: ~2,5–10 tok/s. Blind eval k256: 1503 [1451,1556] e 1508 [1446,1566] vs âncora 1500.- **Nosso alvo:** mesmo autor, `Qwen4-35B-A3B-k160`: núcleo 11,64/14,08 GiB, "DFlash2, 0 experts em disco", 90–105 tok/s (na máquina dele, não nossa).
- **Streaming:** `PipeNetwork/qwen38-mlx` quantiza shard a shard, bit‑idêntico a `nn.quantize`, pico de disco = 1 shard; interrogar 4,84 TB custa 0,39 GB RSS; parity max|delta| 1,907e‑06 com controles negativos (4,338 ao quebrar o dispatch de camada).
- **Residência híbrida:** `Indras-Mirror/Strata-Claude Opus 5.5` prevê o router no hidden anterior e antecipa DMA (`--pf-b 1.0`), censo vivo (`--census`), miss dividida CPU+PCIe: 25,0 tok/s decode, ~400 prefill, 512K. Decode é PCIe‑bound: 26 ms/token de cópia (~22 GB/s) vs 16 ms de kernels. **Soft REAP** (`--prune 25%`, penalty 0,05) deixa experts frios alcançáveis; com `--skip-file 0.15` + renorm, qualidade nível não‑podado.- **Avaliação:** `DJLougen/reap-eval`: Tier‑1 (código/agêntico) <5% de queda relativa + baseline publicada + n≥100 = "Clear Win"; >15% = falha; >10% em Tier‑1 = veto; ≥40% de poda com geração aberta = presumir loop de repetição.

## 2) Na prática

Funciona: poda + quantis com proteção de denso/rotor (FangZhangTNS: 388 tensors BF16, 301 Q8_0, output Q6_K, bordas IQ4_XS); calibração mista salvando o que foco único mata (mtecnic; paper via reap-mlx); overlay em runtime em vez de editar pesos (Strata-GLM: abliteration rank‑1, StrongREJECT 1,7%, arquivo intacto).
Falha/limite: `apply` do reap-mlx ainda não faz writeback em streaming e não traz harness de benchmark; rene98c só tem suite própria (59 testes), MMLU/HumanEval "bem‑vindos"; o blind eval da FangZhangTNS usa 20+15 prompts com juiz fraco — o próprio README diz que IC sobreposto = paridade, não superioridade.

## 3) O que o zylos deve copiar

1. **REAP com calibração mista** (código + escrita + math + function‑calling): é o que mais corta bytes sem perder Tier‑1 (reap-mlx/paper; mtecnic).
2. **Nunca 1–2 bits.** Em 3–4 bits e comprar qualidade com poda: 1–2 bits "destrói" o texto (FangZhangTNS); separar dano de poda vs quantis (reap-eval).
3. **Camadas:** VRAM (censo vivo) + arena pinned RAM + NVMe só como overflow, com prefetch do router no hidden anterior e miss servida por CPU e PCIe em paralelo (Strata-Claude Opus 5.5). Nosso piso é o caminho quente: RAM e SSD fora dele.
4. **Soft REAP > poda dura** — experts podados saem dos tiers quentes mas o router ainda pode pedi‑los (Strata-Claude Opus 5.5). É isso que casa com nosso roteador: o rascunho especulativo prevê quais experts pedir antes.
5. **Rascunho:** não há benchmark de speculative decoding nesta parte — só MTP/DFlash2 citados sem números (FangZhangTNS). Tratar como aposta e medir.
6. **"Decompilador":** replicar o padrão *plan‑file*, não editar pesos: telemetria → `pruning-plan.json` → `apply --dry-run` (reap-mlx); gravação shard a shard com paridade bit‑a‑bit e controles negativos (qwen38-mlx); metadata/overlay em runtime e template embutido no GGUF (Strata-GLM; FangZhangTNS).
7. **Gate de CI** no estilo reap-eval: base‑vs‑poda, n≥100, sonda de repetição e agulha em contexto longo.

## 4) Hype / não serve aqui

`kimi-k3-mlx` (tier mínimo ~870 GB vs teto de 512 GB) e `qwen38-mlx` (4,84 TB) são exercícios de tooling. Strata-Claude Opus 5.5 mede em 4090 24 GB + 90 GB DDR4 (~22 GB/s PCIe 4.0) — bem acima de Laptop 3050 6 GB / 23,7 GB. Os números de "48G+16G" e "32G+8G", os 2.011–2.434 tok/s de prefill e o "0 leitura de disco" exigem RAM que não temos. E throughput, downloads e nome limpo **não** são evidência de qualidade (reap-eval).

— claude-opus-5-5 via GhostCLI · entrada 16026 / saída 8195 tokens
