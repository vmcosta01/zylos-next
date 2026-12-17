<!-- modelo: claude-opus-5-5 -->
## 0) Diagnóstico do material — a coleta falhou

O `experts-poda__hn.json` tem **5 itens** e **nenhum** trata de quantização, MoE, offload ou inferência local. Não há repos, nem posts do r/LocalLLaMA, nem resumos de arXiv, **nem um único número** (velocidade, KLD, PPL, benchmark, RAM). Isso importa porque a instrução foi "usar só o material e não inventar números": não existe base para responder (1), (2) e (4) como pedido. Segue o inventário literal:| Item (fonte: hn.json) | Pontos | Por que não serve |
|---|---|---|
| Show HN: Kimi K2.5 … RouterLab (routerlab.ch/blog/kimi-k2-5) | 1 | Anúncio de hosting/API; não toca量化 nem hardware local |
| Show HN: Shimmer – ADHD coaching | 229 | Fora do tema |
| Show HN: Peak, autoresearch for PRs | 1 | Fora do tema |
| Show HN: Get your coding agent off ~2019 JavaScript | 449 | Fora do tema |
| Valence and HYVE, RT Physics Attention, "Synthetic Organism" | 2 | Título genérico, sem URL, sem conteúdo |

Provável causa: a query usou o termo "experts" (do MoE) e o HN casou com qualquer coisa que falasse de "experts" em sentido leigo. Parte 1 de 1 = o crawl terminou vazio.

## 1) Técnicas concretas do material

**Nenhuma.** Nada de nome de repo, paper ou medição citável. Qualquer técnica que eu listasse aqui viria de memória minha, não do material — e eu marcaria como tal.

## 2) O que funciona na prática

Sem evidência no corpus, não há o que validar. **Não** trate "MoE 4-bit em laptop" como algo comprovado a partir destes dados.

## 3) O que o zylos deveria fazer (base: meu conhecimento, **não** o material)
Aristides de engenharia, rotulado como hipótese a testar:

- **Arquitetura de memória:** com 23,7 GB de RAM (≈19–20 GB utilizáveis no Windows 11) + 6 GB de VRAM, um modelo de ~56,8 B parâmetros em ~4,5 bits ocupa por conta própria o orçamento inteiro. Faça **experts em RAM/mmap, atenção + KV cache + layers iniciais em VRAM**, e meça. (Cálculo meu, não medição de fonte.)- **Roteador de decisao:** manter em VRAM um cache de *expert-selection predita* e pré-buscar (prefetch async via NVMe) os experts previstos do próximo token. É o que torna offload viável: esconder I/O atrás do cálculo.
- **Rascunho especulativo:** draft pequeno (densa, ~0,5–1 B, quantizada mais agressivamente, residente em VRAM) com aceite verificável. Atenção: em MoE com poucos ativos, o gargalo é **memória**, não FLOPs — o ganho especulativo costuma ser menor do que em denso.
- **"Decompilador" de arquivo de modelo:** separe em zylos (a) parser de GGUF/safetensors + re-escrita de metadados/tensormap, (b) de-quantizador/de-requantizador por tensor com escala/zero preservados, (c) decompilador binário real (Ghidra/angr como backend externo) — são projetos independentes; não acople os dois num mesmo binário no v1.
- **Ordem de implementação:** primeiro inferência correta com offload estável (sem OOM, sem swap), depois speed, depois especulação, depois roteamento.

## 4) Hype / o que não serve deste PC

- **APIs/hosting** (item 1 do material): irrelevante ao objetivo.
- **MoE "grande total, pequeno ativo"** parece gratuito em VRAM, mas o custo total precisa caber em RAM+VRAM; 56,8 B @ 4 bits está no limite — a versão "melhor que todas as existentes" exige **3 bits ou experts parciais** e aí PPL/KLD deterioram. Sem medição própria, é marketing.
- **Nota sobre o enunciado:** "35B-A3B" com "56,8 B totais" é inconsistente. Confirme o nome real do modelo e o total de parâmetros antes de dimensionar qualquer coisa.

## 5) Plano de re-coleta (para a parte 2)

Rode queries assim, por fonte:
- **HN/Algolia:** `MoE offload`, `GGUF quantization`, `llama.cpp expert offload`, `KLD quantization error`, `speculative decoding MoE`.
- **r/LocalLLaMA:** `Qwen3 MoE 30B 16GB`, `k-quants KLD`, `RTX 3050 6GB llama`, `--n-cpu-moe`.- **GitHub:** `ggml-org/llama.cpp`, `turboderp/exllamav2/exllamav3`, `ggerganov`, `bartowski` (KLD/quants), `lellansin/ktransformers`.
- **arXiv:** busca por "quantization KL divergence MoE", "expert offloading inference".Traga a parte 2 com os números e eu comparo com o desenho do zylos ponto a ponto.

— claude-opus-5-5 via GhostCLI · entrada 1196 / saída 1907 tokens
