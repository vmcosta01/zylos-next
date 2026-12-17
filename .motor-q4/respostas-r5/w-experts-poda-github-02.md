<!-- modelo: claude-sonnet-5-5 -->
## Aviso de escopo (importante)
O "material" desta parte (parte 3 de 3) chegou com **apenas 2 repositórios GitHub**, e nenhum dos dois trata de quantização 4-bit, offload de MoE para SSD/RAM/GPU, roteamento de inferência, speculative decoding ou descompilação. **Não há nenhum post do r/LocalLLaMA, nenhum Hacker News e nenhum resumo de arXiv** neste trecho. Portanto não existem números de KLD, PPL, tokens/s, RAM ou benchmarks a citar. Não vou fabricar nenhum.

---## (1) Técnicas/ideias que de fato aparecem no material

**`amirahali2008wp-sudo/sparrow-mlp`** (1 estrela, último push 2025‑09‑13) — "biblioteca PyTorch para MLPs auto-ramificadas (self-pruning) usando MoE e Layer Skipping". Aparecem duas ideias concretas de arquitetura:
- **Dynamic Depth (roteamento global):** um roteador de topo aprende a ativar **ou ignorar camadas inteiras**, encontrando o caminho computacional mais eficiente por entrada.
- **MoE local + Two-Tower Router:** cada camada escondida é uma camada MoE com vários "experts" menores; um roteador de duas torres escolhe o expert mais relevante por camada.
- **Regularizadores explícitos na loss:** `total_loss = loss_cls + layer_sparsity_lambda * layer_gates_values.sum() + load_balancing_alpha * balancing_loss - entropy_lambda * entropy`. É o único "receituário" quantitativo do repo — mas são **hiperparâmetros do exemplo** (`layer_sparsity_lambda=0.01`, `load_balancing_alpha=0.01`, `entropy_lambda=0.0`, `hidden_dim=32`, `num_hidden_layers=2`, `num_experts=4`, `expert_hidden_size=128`, 500 épocas), não resultados medidos.

**`AmeeJoshi-MCA/Spotify-User-Behavior-Analytics-PowerBI`** — dashboard Power BI de comportamento de escuta. Números presentes: 150K faixas tocadas, 5.341,54 h, 7.907 álbuns, 4.112 artistas, 13.665 faixas, **Repeat Rate 90,88%**, **Shuffle 74,46%**, **Skip Ratio 5,25%**. Isso é análise de música — **zero transferível** para inferência de MoE.

---
## (2) O que funciona de verdade na prática (e o que falhou)
**Não há dado de prática.** Sem posts de usuários, sem comentários, sem benchmark independente. O único "claim" operacional é do próprio README do Sparrow (auto-declarado), e o exemplo de validação dele é o dataset **Iris** (4 atributos, 3 classes) — escala de brinquedo. Com 1 estrela, não há prova de nada. Registro honesto: **falha do material, não falha da técnica.**

---

## (3) O que o zylos deve copiar ou combinar
Copiar **ideias de roteamento**, não código (Sparrow é PyTorch, MLP, 1 estrela; MIT — pode inspirar):
1. **Padrão de dois estágios para o seu roteador de decisão:** o "roteador global" (Sparrow, Dynamic Depth) é o análogo direto de um gate barato que decide *antes* de tocar o modelo grande. Implementar em Rust como scoring de duas torres (encoder pequeno + tabela de experts) é uma arquitetura já validada conceitualmente no repo.
2. **Penalidade de esparsidade sobre os gates** (`layer_sparsity_lambda` sobre `layer_gates_values.sum()`): num MoE que você vai **streamar do SSD**, cada expert adicional por token é um page fault. Forçar esparsidade é a alavanca que reduz I/O de NVMe, não só FLOPs.
3. **Load-balancing explícito** (`load_balancing_alpha`): expert "quente" = mesmo bloco relido do NVMe em loop. Balancear evita isso — relevante no seu caso de uma forma nenhuma nos papers genéricos de MoE.
4. **Entropy bonus** durante a **destilação** de Qwen4‑35B‑A3B → alvo 4‑bit: mantém o roteador explorando em vez de colapsar num único expert cedo.
5. **Layer skipping como escada de degradação sob pressão de RAM**: quando o SO sinaliza falta de memória, pular camadas é melhor que thrash de swap.

**Caveat explícito:** nada acima é medido no material. Zylos precisa benchmarkar internamente (tokens/s, pico de RAM residente, faltas de página no NVMe) — não pode assumir ganho.

---

## (4) Hype / que não serve para o seu PC

- **Sparrow:** sem números, sem transformer, sem KV cache, sem mmap/quantização/CUDA. Não resolve 6 GB VRAM + 23,7 GB RAM + NVMe em conjunto.
- **Repo do Spotify/Power BI:** irrelevantes; os KPIs são de escuta musical.
- **A meta 4‑bit em si:** este material **não** evidencia que uma versão ~4 bits rode com velocidade utilizável nesse hardware. Qualquer afirmação sobre isso viria de fora do material — logo, tratar como hipótese a validar, não como fato.
- **Sobre o "decompilador":** nenhuma fonte do material fala disso. Não há base para planejar por aqui.

**Recomendação:** se houver partes 1 e 2 ou material de arXiv/Reddit sobre MoE offload, me envie — é onde estão os números que faltam.

— claude-sonnet-5-5 via GhostCLI · entrada 3048 / saída 3012 tokens
