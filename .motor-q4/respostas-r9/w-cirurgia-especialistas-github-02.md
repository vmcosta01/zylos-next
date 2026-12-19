<!-- modelo: claude-fable-5.2 -->
## 1) Técnicas concretas que aparecem (com número medido)
**Upcycling denso→MoE e o "invariante de identidade"**
- `bitzy21ro/llm2moe`: copia o FFN em N expertos + router top-k renormalizado (soma 1) → o MoE **reproduz exatamente os logits do denso em init**. Medido: `verify` em SmolLM2-135M dá **diff relativo máx 4,8e-06 e 100% de acordo de argmax**; 135M → **692M totais / 214M ativos**. Também tem `--init drop` estilo Drop-Upcycling com **"279× menos memória que a implementação de referência do paper"** e suíte de 20 testes em CPU.
- `AbdulKabeerImtiaz/Dense-to-Sparse-MoE-Upcycling` (Qwen2.5-3B, 6 camadas FFN → 4 expertos top-2): conversão preservada — **PPL WikiText-2 9,005 (denso) vs 9,006 (MoE)**, diff de logit **4,2e-05**, **98,42%** de próximo-token igual. Treinando 50M tokens: PPL validação prose 7,905→**7,880** (−0,32%), urdu 4,047→**3,978** (−1,70%), math 3,404→**3,379** (−0,75%); e **ganha de `dense2x` (denso com FFN 2× mais largo, compute igual) em todos**: −1,95% / −0,53% / −3,69%.- `shihengzhang/dense2moe` (Qwen2.5-0.5B): **split (MoEfication) mantém parâmetros mas corta capacidade para 25% (top-2/8) → loss 4→14 (despencou)**; **duplicate: 494M→2744M (5,6×) e loss 4,16 se mantém**. Diferenciação de expertos medida: **divergence 0,64→5,64 (9×)**.
- `vasanthsreeram/marco-moe-apple-silicon`: drop-upcycling (split em 4 fatias, réplica 64×, escala λ=64^(1/3)≈4,0, drop 10% + reinit gaussiano, router N(0,0,01)) → **4,73B totais / ~270M ativos, 256 expertos, 4 ativos**.
- `Nakamura et al., "Drop-Upcycling"` (ICLR 2025): reinit parcial; infra citada: **Megatron-LM (fork llm-jp)**, **rioyokotalab/moe-recipes**, eval com **swallow-llm/swallow-evaluation**.
- `arman1o1/nano-flint-moe-grpo`: 1 experto compartilhado congelado + 8 experts **low-rank (Rank-128)**, top-2, **aux-loss-free** com bias dinâmico Δb_i=η·sign(c̄−c_i) + router z-loss λ_z=1e-3; **191,59M parâmetros treináveis = 2,5% de 7,81B**. Em MBPP-150: **Pass@1 78,67% vs 32,00% do Qwen2.5-Coder-7B (2,46×)**, Pass@2 82,67% vs 79,33%, **runtime −24,6% (1.712,8s vs 2.272,2s)**, carga por experto **11,8–13,4% (ideal 12,5%), H=2,02 vs ln8≈2,08**.
- `Kineyo/Kaze-MoE`: 1 shared + 7 routed top-2, **Aux-Loss-Free**, **GQA 3:1 reduzindo KV-cache em 66%**; **1,02B/315M ativos**; export **GGUF Q4_K_M / IQ4_XS / Q8_0**; tokenização prévia em `/dev/shm` (uint16) para matar gargalo de I/O; alvo edge **sem GPU dedicada**, via `llama.cpp`.
## 2) O que funciona de verdade / o que falhou

- **Funciona**: identidade de init verificável (llm2moe 4,8e-06; AbdulKabeer 4,2e-05/98,42%; GDS-parT-MoE mantém **84,8% e val 0,8479 vs denso 0,8487** antes de treinar). Ganho real vem **depois de continued training** — e a vantagem sobre denso compute-matched é consistente no repositório AbdulKabeer.
- **Falhou**: (a) generalização — no WikiText-2 *test* (artigos novos) o MoE ficou **+1,05% pior que o denso** [+0,95,+1.15]; (b) VQA: **MoE 45,74% vs denso 65,17% (−19,43 pontos)**, com tokens de imagem roteados quase aleatoriamente e palavras colapsando nos expertos 1 e 3, enquanto **o load-balance ficou em 1,0006–1,0041 e não viu nada** (imagen = 91,5% dos tokens); expertos mudaram 1,7–5,1% e o router 7,5–39%; (c) treino de só router "recuperação limitada" (dense2moe); (d) denso-expert desperdiça **64× FLOPs** (marco-moe).
- **Pré-condição dura**: `dense2moe` é explícito — upcycling "é protótipo de pesquisa, **sem vLLM**, ou seja, ativação esparsa não vira speedup real".

## 3) O que o zylos deve copiar/combinar

1. **Copiar `llm2moe` como contrato de correção**: converter só se `verify` passar (diff ~1e-5, 100% argmax). Isso te dá um "não-quebrou" mensurável a cada etapa do cirurgião — vale mais que qualquer ganho de benchmark.
2. **Copiar `duplicate`/drop-upcycling, nunca `split`** (dense2moe: loss 4→14 é a resposta direta ao risco do teu plano de "aumentar totais mantendo ~3B ativos").
3. **Combinar expert compartilhado + aux-loss-free + z-loss** (nano-flint-moe-grpo, Kaze) para o balancear não colapsar — exatamente a falha diagnosticada no repo AbdulKabeer.
4. **MoE só nas camadas profundas** (`--moe_layers 3,5,7`, GDS-parT-MoE; ETETMoE usa **camadas 0–15 densas + 16–23 MoE**): protege capacidade crítica e encaixa num orçamento de RAM/VRAM.
5. **Seleção de dados por entropia de token** (smolmoe-upcycling: estratificação por audience/formato, orçamento fixo) + **PPL balanceado `exp(CE)×exp(β(1−B))`** como métrica de qualidade do upcycle.
6. **Roteador/rascunho especulativo**: nano-flint é a evidência mais forte de que treino barato em cima de upcycling muda comportamento (Pass@1 2,46×, −24,6% runtime) — é o caminho mais barato para o roteador do zylos, mas só com verificador externo (sandbox de testes) como no GRPO deles.
7. **Nível de precisão/servindo**: Kaze é o único do material que já fecha o ciclo safetensors→**GGUF Q4_K_M/IQ4_XS** e edge sem GPU — o template certo para o "~4 bits".

## 4) Hype / não serve para o nosso PC

- **Marco-MoE-Apple-Silicon**: 6.874 tok/s e 2.293× de spread são **MLX/Metal em M3 Ultra 96GB**. Não serve para Windows+RTX 3050; a lição transferível é só qualitativa: *dispatch esparsa mal feita mata a máquina* (kernel panic, **2,68GB intermediário por camada/forward**, GPU travada **93s+**).
- **ETETMoE**: "6–8 GB de VRAM em bf16" não cabe numa 3050 de 6 GB; e o pipeline completo deles roda em RTX 4060 Laptop — treino fora de cogitação.- **Nano-flint (A100) e AbdulKabeer (L4)**: números de capacidade, não de velocidade no teu PC.
- **Gap honesto**: esta parte (3/4) **não mede nada** sobre quantização 4 bits, offload SSD+RAM+GPU ou tok/s em 6 GB — não dá para prometer "melhor que todas as existentes" a partir dela.

— claude-fable-5.2 via GhostCLI · entrada 15166 / saída 4909 tokens
