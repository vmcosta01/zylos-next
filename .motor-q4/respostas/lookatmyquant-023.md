<!-- modelo: claude-fable-5.2 -->
## 1) O que este código faz de verdade

Só uma coisa: troca a implementação de atenção linear (gated delta rule) do Qwen3.5.

- `chunk_rule(...)` reimplementa `M.torch_chunk_gated_delta_rule` (transformers) e mantém todo o resto idêntico: padding para múltiplo de `chunk_size`, l2norm opcional, `g.cumsum`, `decay_mask`, `A = -(k_beta @ keyᵀ * decay_mask)` estritamente triangular.- A única mudança real: o loop de 63 passos que resolvia `(I − A)⁻¹` linha por linha vira **uma** chamada a `torch.linalg.solve_triangular(eye - A, eye.expand_as(A), upper=False, unitriangular=True)`.
- `install()` faz monkeypatch: `M.torch_chunk_gated_delta_rule = chunk_rule`.

Detalhes que importam: ele calcula a **matriz inversa completa** e depois multiplica por `v_beta` e por `k_beta·g.exp()`. Poderiam ser dois solves triangulares — é desperdício evitável, e a inversa explícita aloca um bloco (B,H,chunks,64,64) em float32.
## 2) Quantização, calibração, bits, formato, métrica, velocidade
**Nada.** Não há um byte de quantização, calibração, alocação de bits, formato de arquivo, KL nem holdout aqui. É otimização de kernel de atenção. O docstring diz "experiments in the docstring of install()" — `install()` não tem experimento nenhum; a alegação de equivalência "to rounding" **não é verificável neste arquivo**.
## 3) CPU vs GPU

Todos os `torch.*` funcionam em CPU, mas o ganho é de paralelismo: `solve_triangular` batched, matmuls 64×64 e o loop sobre chunks. Em CPU com i5-13420H isso é quase certamente mais lento que o loop original em muitos casos, e a memória do float32 (B,H,chunks,64,64) é o risco. Exige um transformers com `modeling_qwen3_5`; se a classe capturou a função antes do patch, `install()` não tem efeito — verifique antes de confiar.

## 4) Números concretos

`chunk_size=64`; 63 passos eliminados; "24 das 32 camadas do 4B"; ~0,8 s por passada de treino num **B200**, para 4 ou 8 janelas; eps=1e-6; escala `1/sqrt(k_head_dim)`.## 5) Para o zylos

**Copiar:** a *ideia* — substituir loop escalar sequencial por solve triangular batched — e o padrão de "monkeypatch com fallback" (`original` guardado). Se o seu Qwen4-35B-A3B tiver camadas lineares, vale na **prefill/pontuação de janela longa**, e o inverso explícito deve virar dois solves.

**Não serve:** o objetivo declarado é inference de 3B ativos em 6 GB VRAM + RAM + SSD. Este arquivo diz explicitamente que **não toca o caminho de geração token-a-token**. O número de 0,8 s é treino, em B200. Zero relação com quantizar 4 bits ou com "melhorar o modelo".

**Aviso:** não use este repo como base de quantização. Ele é infraestrutura de kernel para outra arquitetura e outro hardware.

— claude-fable-5.2 via GhostCLI · entrada 1565 / saída 2270 tokens
