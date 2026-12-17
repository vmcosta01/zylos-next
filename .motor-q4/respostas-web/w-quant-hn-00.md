<!-- modelo: claude-opus-5-5 -->
# Auditoria do material (`quant__hn.json`)

**Aviso de base:** o arquivo é um índice de 17 itens do HN com *título, URL e pontos*. Não há textos de posts, nem comentários, nem medições de KLD/PPL, nem qualquer menção a Qwen4-35B-A3B, a "decompilador" ou a roteamento deExperts. Os únicos números disponíveis são (a) pontos/data e (b) números que estão **dentro dos títulos**. Trato-os como alegações não verificadas.

## 1) Técnicas que aparecem (com o número que existe)

| Item | Técnica | Número real no material |
|---|---|---|
| "Ask HN: HotPin – lossless 120B MoE inference on 24GB RAM (CPU, 50 loc)" (14 pts, 2026-07-25, sem URL) | Inferência MoE só em RAM/CPU, alegando "lossless" | 120B, 24 GB RAM, "50" (tokens/s, não especificado), CPU |
| "Show HN: Getting Claude Opus 5.5 running on my slow computer" — `JustVugg/colibri` (937 pts, 2026-07-09) | Rodar MoE grande em hardware lento | 937 pontos — **o mais alto do corpus** |
| `AmanPriyanshu/gpt-oss-6.6b-specialized-all-pruned-moe-only-8-experts` (4 pts) | Poda de experts → modelo especializado de 8 experts | 6.6B no título |
| `AmanPriyanshu/GPT-OSS-MoE-ExpertFingerprinting` (3 pts) | "Pruning GPT-OSS 4.8B to 20B (232 models)" — fingerprinting de experts, 232 modelos | 232 modelos, 4.8B, 20B |
| tweet `junrushao` (12 pts, 2023-07-20) | "MLC LLM: 70B Llama-2-4bit on MacBook at 50%-80% speed of A100" | 4bit, 70B, 50–80% de A100 |
| "Show HN: I built a 2nd-order PyTorch optimizer… that runs on 16GB GPUs" (2 pts, 2026-04-29) | Otimizador de 2ª ordem com pouca VRAM | 16 GB |
| `gotzmann/collider` (3 pts, 2023-11-30) | "local LLM debug and inference at warp speed" | sem número |
| "I've tested some local LLMs on prosumer hardware" (7 pts, 2026-08-23, sem URL) | Relato de benchmarks de mesa | sem número |

## 2) O que funciona "de verdade" segundo usuários

Honestamente: **não há evidência de uso no material**, porque não há comentários nem repositórios avaliados. Sinais fracos:
- **Colibri (937 pts)** é o único item com validação social forte e é exatamente o nosso caso ("computador lento"). É a referência obrigatória, mas 937 pontos ≠ números prestacionais.
- **HotPin** tem alegação ("lossless", "50 loc") **sem URL e sem repositório** → 14 pontos e nenhuma artefato. Tratar como promessa.
- **MLC LLM** (12 pts) tem número, mas de 2023 e comparado a A100 em MacBook.
- Falhou/não existe no corpus: qualquer coisa sobre Qwen4-35B-A3B, KLD, PPL, roteador, draft especulativo ou decodificação de binários. Não há como afirmar que isso funciona.
## 3) O que o zylos deve copiar/combinar

1. **Híbrido HotPin + MLC**: HotPin é o único caminho no material para MoE gigante vivendo em RAM (nosso limite é 23,7 GB), e MLC é a única técnica 4-bit citada. Como o Qwen4-35B-A3B tem ~3 B ativos, dá para manter *shared layers + attn* quantizados em VRAM (6 GB) e **fazer streaming de experts frios da RAM/NVMe** — é a única arquitetura que os itens do corpus sugerem para "SSD+RAM+GPU juntos".
2. **Fingerprinting/poda de experts** (`GPT-OSS-MoE-ExpertFingerprinting`, 232 modelos): é o único método do corpus para *reduzir* o modelo de verdade, e casa com o nosso objetivo de "melhor que todas as existentes" — um subconjunto de experts por tarefa tende a bater um quant genérico no mesmo orçamento.
3. **Colibri como blueprint de engenharia** (paginação, mmap, prefetch): alto engajamento, mesmo assunto.
4. **`collider`** é o análogo mais próximo do nosso "decompilador/inspector": leitura do arquivo de modelo + debug em runtime.
5. **Roteador**: o único item é o blog do RouterLab (1 pt) — apoio fraco; implementar por conta própria, sem esperar respaldo do corpus.
## 4) Hype / inútil para o nosso PC- **MLC 2023/A100** (12 pts): baseline velho e incomparável a RTX 3050 Laptop 6 GB.
- **Otimizador de 2ª ordem em 16 GB GPU** (2 pts): nós temos 6 GB VRAM.
- **Kimi K2.5 na RouterLab** (1 pt): hosting suíço, fora de escopo.
- **Trump-Forecaster, "11 anos, MoE por $1", "8 modelos menores > 1 gigante", chatbot de iPhone, transcrição no Mac, "65B nos meus textos", mapa de linguagem (162 pts)**: nenhum número prestacional ou nenhum relação com o nosso problema de memória.
- **Os dois "Ask HN" sem URL** (14 e 8 pts): perguntas, não resultados.

**Conclusão:** o corpus é uma pista, não um benchmark. Nada aqui autoriza alegar superioridade; a aposta defensável é a combinação *expert-streaming em RAM/SSD + quant 4-bit do núcleo + poda por fingerprinting*.

— claude-opus-5-5 via GhostCLI · entrada 1660 / saída 3033 tokens
