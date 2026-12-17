<!-- modelo: claude-opus-5-5 -->
## 1) O que este "código" faz de verdade
**Nada — o trecho colado é o README, não código.** Não há uma função, classe, assinatura ou arquivo de implementação; é prosa promocional com placeholders de template (`<!-- n:bench.rows.1.tok_s -->`) e tabelas geradas por `docs/cards/build.py`. Ele *lista* módulos (`engine/nord`, `engine/vision`, `quant`, `engine/gate`, `calib`, `bench`, `devices`) e manda o agente seguir `AGENTS.md`, mas nenhuma lógica aparece. Para o seu objetivo eu precisaria do `quant/`, `PIPELINE.md` e `docs/HISTORY.md`.
## 2) Quantização, calibração, bits por peça, formato, métrica, velocidade
Tudo que você pediu está **ausente**. Só há alegações: "256 expertos por camada a ~2 bits, ajustados para continuar próximos do modelo completo"; speculative decoding com head pequeno ("3–4 palavras por passada"); gate de release = mesmos prompts, duas corridas, aborta se esquentar; qualidade "casa com o modelo completo em texto held-out". **Nenhum** KL, holdout dimensionado, matriz de importância, regra de bits por tensor/camada, formato de arquivo, nem latência de page-in de expertos. Números de velocidade só como faixa, sem metodologia visível.
## 3) CPU vs GPU
Celular: **100% CPU** ("no GPU e no cloud"), exigindo root para pinar memória e núcleos; a vision tower roda como helper. GPU aparece apenas como marcador "PC only" na tabela. **Não existe nada de CUDA/VRAM/offload** — exatamente o que o zylos precisa na RTX 3050.

## 4) Números concretos
~24 GB de modelo; ~8 GB de RAM em uso; Nord: **7,7–8,8 tok/s** (8 expertos) e **10,7–11,3 tok/s** (4 expertos); climbing 3,8 → 11,9 tok/s. Bench vs Q8_0 de 8 expertos: GSM8K 93,0 vs 97,2; MMLU 85,7 vs 86,1; HumanEval 88,4 vs 92,7; MBPP 79,8 vs 86,0; IFEval 76,7 vs 80,0. Loops de repetição em 1.462 respostas: 0 (Q8), 7 (8 expertos), 87 (4 expertos). Foto: ~17 s de leitura, ~33 s de resposta. Prompt de 28.559 tokens. Requisitos: 10–12 GB RAM, ~30 GB livres.

## 5) Zylos: copiar e não copiar
**Copiar (ideias, não código):**
- **Expert residency por orçamento**: calcular quantos "expertes quentes" cabem e puxar o resto do storage sob demanda — mapeia direto para RAM+NVMe.
- **Speculative decoding como amortecedor**: com só ~3B ativos, um draft head é o maior ganho quando o gargalo é I/O.
- **Métrica de loops de repetição** como sinal barato de degradação por quantização (0 → 7 → 87 é um detector excelente e fácil de reproduzir).
- **Gate de release**: só aceita mudança se for mais rápida *e* igual ao modelo cheio em holdout.
- **Docs dirigidos por `numbers.json`** + build; e `NORD_TOPK`-like como knob único de velocidade/qualidade.- Cancelamento imediato e contexto que cresce com a RAM.

**Não serve:** todo o Android (root, bootloader, pinagem, térmico, Tailscale); a aposta em **2 bits** e em expert-count como único knob; a ausência de GPU/CUDA; e arquivos prontos — a ambición de **quantizar e melhorar o modelo** depende de `PIPELINE.md`, que não veio. Nada de KL/calibração aqui.

**Encaixe no seu alvo:** 23,7 GB RAM + 6 GB VRAM ≈ 25–28 GB úteis. 56,8B a ~4 bits (~28–32 GB) **não fecha**; seria necessário 2,5–3 bits misto ou mais page-in. Valide as alegações em `bench/results` antes de herdar qualquer número.

— claude-opus-5-5 via GhostCLI · entrada 2545 / saída 2803 tokens
