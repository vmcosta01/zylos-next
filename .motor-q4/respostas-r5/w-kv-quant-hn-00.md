<!-- modelo: claude-opus-5-5 -->
## Aviso sobre a base de material

O "material coletado" contém **apenas 8 registros com título, URL, pontos do HN e data**. Não há um único número técnico: nenhum tok/s, KLD, PPL, RAM ou benchmark. Também **não há comentários** de r/LocalLLaMA nem threads de HN — só submissões. Portanto, onde você pediu "o número medido", a resposta honesta é: não existe no material. Não vou fabricar métricas.

---

## (1) Técnicas/ideias que aparecem

- **KVarN** — `github.com/huawei-csl/KVarN`, 143 pts, 2026-06-04. Descrito como *"Native vLLM backend for KV-cache quantization"*: a ideia-chave é KV quant como **backend nativo do runtime**, não camada acoplada por fora. É o único item com tração real no material.
- **"16-Bit to 1-Bit: Visual KV Cache Quantization"** — arXiv 2502.14882, 87 pts. Quantização de KV **visual** (título indica 16→1 bit; é claim do título, não medição verificada aqui), foco multimodal.
- **"INT2 KV-cache quantization is getting surprisingly good"** — arXiv 2608.02691, 3 pts. Só o título; sem números no material.
- **AutoQuant KV** — NVIDIA Model Optimizer, 2 pts. **Mixed-precision automático** para KV cache: decidir bits por tensor/camada em vez de um bits único.- **SAW-INT4** — arXiv 2604.19157, 2 pts. *"System-Aware"* 4-bit para serving real: a quantização considera a máquina, não só a perplexidade.
- **TurboQuant** — darshanfofadiya.com, 1 pt. Título promete **3,5 bits com zero perda**; origem é página de terceiros, não o paper original.
- **HyperCache** — `github.com/SamGanYX/HyperCache`, 2 pts. KV distribuído + **reuso de RoPE relativo**.
- **"Diffusion LLM..."** — 3 pts. Fora do tema kv-quant.

## (2) O que funciona na prática (e o que falhou)
Não há evidência de uso no material: **zero relatos de usuários**. O único sinal utilizável é atenção: KVarN (143) e o paper visual (87) se destacam; os outros seis somam 11 pontos entre todos. Isso mede interesse, não qualidade. Nada está documentado como "falhou" — o item de diffusion LLM é o único claramente fora do escopo.

## (3) O que o zylos deveria copiar/combinar
1. **Copiar o padrão do KVarN (arquitetura, não código).** O ganho conceitual é fazer KV quant *dentro* do engine: kernels e layouts próprios no Rust do zylos, com KV int4 no mesmo buffer dos pesos. É o que casa com "SSD + RAM + GPU juntos sem travar": se o layout de KV é seu, você decide o que fica em VRAM (janela quente) e o que fica em RAM (histórico), sem copias duplas.
2. **Copiar AutoQuant KV + SAW-INT4 e combiná-los.** AutoQuant dá *onde* gastar bits; SAW-INT4 dá *por que o sistema manda*. Para o seu alvo de ~4 bits, a combinação é: mixed-precision escolhido automaticamente + orçamento de bits definido pelo inventário real (6 GB VRAM / 23,7 GB RAM), não por um alvo fixo de bits.
3. **Copiar o "reuso de RoPE relativo" do HyperCache**, descartando a parte "distribuída". Reuso de posição é o que permite prefixo/caching persistente entre sessões e entre o modelo principal e o rascunho — útil para o seu router e para speculative decoding, porque rascunho e alvo compartilham prefixo.4. **Não copiar o paper visual (87 pts)** se o alvo for texto puro: é KV de imagens.
5. **Router, rascunho especulativo e decompilador: nenhum dos 8 itens trata disso.** Não há base no material para projeto; decidir por conta própria.

## (4) Hype / não serve para este PC

- **"Zero Accuracy Loss" (TurboQuant, 1 pt)** e **"surprisingly good" em INT2 (3 pts, sem dados)**: claims de título. Trate como hipótese a validar com KLD contra FP16 no seu próprio MoE.
- **KVarN depende de vLLM.** Se o zylos não roda vLLM (o que é plausível no seu stack Windows/RTX 3050 6 GB), o repositório vale como **referência de design**, não como código aproveitável.
- **"Distribuído" (HyperCache)**: não serve para um PC único.
- **Diffusion LLM (3 pts)**: ruído, ignore.
- **Pontos do HN ≠ qualidade técnica.** Só dois itens passam de 3 pontos.
- **Cálculo meu (não vem do material), a partir dos seus números:** 56,8 B parâmetros a 4 bits ≈ ~28 GB de pesos, contra ~29,7 GB somando RAM+VRAM — com SO Windows e KV inclusive. Isso deixa quase sem margem, o que reforça a escolha do SAW-INT4/AutoQuant (bits por camada) em vez de um 4-bit uniforme.

**Lacuna principal:** para decidir de verdade, o material precisa de números medidos (toks/s, PPL, KLD, pico de RAM). Peça uma nova coleta com os comentários das threads, não só os títulos.

— claude-opus-5-5 via GhostCLI · entrada 1446 / saída 3172 tokens
