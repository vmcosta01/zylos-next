<!-- modelo: claude-fable-5.2 -->
## 1) Técnicas/ideias concretas que o material traz (e os números que existem)
- **runNburn** (`github.com/coderredlab/runNburn`, Show HN 2026‑07‑30, 11 pts) — título: "Run a 295B MoE from a 98GB GGUF on a 64GB RAM Desktop". É o único caso de MoE grande rodando majoritariamente de RAM no material.
- **KTransformers** (`github.com/kvcache-ai/ktransformers`) — Show HN 2024‑08‑29 (20 pts): "236B Model and 1M Context LLM Inference on Local Machines"; Show HN 2025‑02‑10 (14 pts): "671B DeepSeek‑R1 on a Single Machine — **286 tokens/s Prefill**". **Único número de throughput de todo o material, e é só prefill.**
- **KTransformers 0.7** (Phoronix, 3 e 2 pts, 2026‑08) — expansão de suporte a **AVX‑512** para AMD EPYC.
- **HotPin** (Ask HN, 2026‑07‑25, 14 pts) — "lossless 120B MoE inference on **24GB RAM** (CPU, 50 loc)". "Lossless" está só no título; **não há KLD, PPL ou RAM medida no material**.
- **LLM in a Flash** (arXiv 2312.11514 / HF papers, **252 pts**, 2023‑12‑20; @_akhaliq 15 pts; reapostagens de 12 e 18 pts) — a referência canônica de "inferência com memória limitada" (Apple, via tweet).
- **PowerInfer** (SJTU‑IPADS, 2023‑12‑20, **417 pts** + PDF 84 pts) — servir LLM rápido em **GPU consumer‑grade**; **PowerInfer‑2** (powerinfer.ai/v2; arXiv 2406.06282, 1 pt) — versão smartphone.
- **Ask HN: "Why no inference directly from flash/SSD?"** — 1 pt, 2025‑09‑08: a pergunta aparece, sem tração nem respostas registradas.

## 2) O que funciona na prática (e o que falhou)

**Ressalva obrigatória:** o JSON contém apenas título, URL, pontos e data. **Não há corpo de post, nem comentários do r/LocalLLaMA (apesar do briefing), nem nenhum número de KLD/PPL/RAM medido.** Logo, não dá para afirmar o que "funciona de verdade" — só tração da comunidade:
- **Tração alta (ideias validadas):** PowerInfer (417 pts) e LLM in a Flash (252 pts). Ou seja: *esparsidade + GPU consumer* e *offload de memória limitada* são as duas apostas que a comunidade confirmou.
- **Tração média/nicho:** KTransformers (14–20 pts), HotPin (14), runNburn (11).
- **Falhas:** nada documentado no material. O único sinal negativo é a pergunta sobre inferência direta de SSD ter **1 ponto e nenhuma resposta** — indício de lacuna, não de refutação.

## 3) O que o zylos deveria copiar/combinar

1. **Núcleo: híbrido CPU+GPU guiado por esparsidade (PowerInfer/SJTU‑IPADS).** Com ~3 B ativos de 56,8 B, só uma fração dos experts é tocada por token — é exatamente o perfil em que a ideia do PowerInfer rende. É a espinha dorsal que permite usar RAM e GPU ao mesmo tempo sem travar.
2. **Hot‑pin de experts (HotPin, 24 GB RAM/CPU).** O paralelo direto: nosso orçamento é 23,7 GB. Pela aritmética do próprio briefing (56,8 B × 4 bits ≈ 28 GB), **o modelo não cabe em RAM** — a lição extraída do HotPin é "residir o quente, buscar o frio", não "caber tudo".
3. **Prefill na GPU, decode de experts na RAM/CPU (KTransformers).** É o único com número (286 t/s de prefill), e prefill é o gargalo típico de laptop.
4. **NVMe como tier

⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-fable-5.2 via GhostCLI · entrada 2225 / saída 3500 tokens
