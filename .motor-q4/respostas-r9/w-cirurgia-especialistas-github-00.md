<!-- modelo: claude-sonnet-5-5 -->
Nota: chegou apenas o bloco `cirurgia-especialistas__github.json` (parte 1/4). Não há itens de r/LocalLLaMA, HN ou arXiv direto no material — logo, tudo abaixo é de repositórios GitHub, exceto o paper arXiv 2510.13999 citado dentro de `0xSero/reap-mlx`.
## 1) Técnicas concretas, com número
- **REAP** (arXiv 2510.13999, via `reap-mlx`): score = soma(norma de ativação × peso do roteador)/total de tokens (`mtecnic/research-test-Qwen3-Coder-Next-REAP-AWQ`). Calibração ≤110B: **1.024 amostras empacotadas em 2.048 tokens**; ≥110B: 12.228 amostras/16.384. **Domínio manda**: modelo de código calibrado em `c4` degrada muito; `evol-codealpaca` preserva (`reap-mlx`).
- `mtecnic`: 20% podado (512→410) + AWQ W4A16 group 32, calibração de 256 amostras; `mlp.gate` e `shared_expert_gate` em precisão cheia.
- `rene98c/qwen3.5-reap-15`: 15% (512→436), 807→678 GB, pass rate **81%→84%** em 118 runs, saliency removido 5,09%.
- `Indras-Mirror/Strata-Claude Sonnet 5.5`: **soft REAP** (`--prune` 25%, penalidade 0,05) + `--skip-file 0.15 --renorm-skip` = qualidade nível não-podado; 25,0 tok/s decode, ~390–400 prefill @512K (4090 24 GB + 90 GB RAM); ppl 5,273/3,601 (Q6_K) vs 5,355 (+1,6%) q4_k e 5,598 (+6,2%) q5_k; decode **PCIe-bound**: 26 ms/token no motor H2D (~22 GB/s) contra 16 ms de kernels.
- `PipeNetwork/qwen38-mlx`: curva de over-pruning — reap50 (256/512) err 0,4870/cos 0,8941; reap60 (205/512) 0,5583/0,8710; reap75 (128/512) 0,7287/0,8202.
- `FangZhangTNS` V2-ZH/EN: 512→256/192, experts 20,47–30,47 GiB; 48G+16G: 48,7–78,4 tok/s e prefill 4K 2.011–2.434 tok/s com 0 leitura de disco; blind eval 1525/1503/1508/1492 contra âncora 1500. **O dado mais próximo do nosso alvo**: o `Qwen4-35B-A3B-k160` dele — núcleo 11,64/14,08 GiB, 90–105 tok/s, 0 expert em disco.
- Custo do swap: 32 GB com experts em SSD = **2,5–10 tok/s** (`FangZhang`).- `DJLougen/reap-eval`: <5% relativo = Clear Win; 5–15% marginal; >15% falha; **veto Tier-1 (agêntico/código) >10%**; ≥40% podado + geração aberta = presumir loop de repetição.

## 2) O que funciona (e o que falhou)

Funciona: REAP com calibração multi-dataset somando acumuladores (`mtecnic`); proteção de super-experts e de camada densa em BF16/Q8_0 (`FangZhang`); hot cache VRAM + arena pinned com prefetch em segunda stream e "live census" (`Strata-Claude Sonnet 5.5`); conversão em streaming com paridade numérica (`qwen38-mlx`: max|delta| 1,9e-06, e controles negativos mostrando que quebrar `layer_type` move a saída em 4,338).Falhou/falta: `reap-mlx` não faz writeback em streaming no `apply` e não traz harness de benchmark; `rene98c` não tem benchmark padrão; `FangZhang` declara CI sobrepostas = paridade, não superioridade, com código podado e conhecimento enciclopédico 33–40% vs 70%; `kimi-k3-mlx` avisa que `A_log` no layout errado dá "silent garbage", pego só por teste.

## 3) O que o zylos deve copiar/combinar

- **Meta-fixada: 0 expert em disco** (`FangZhang`), porque o material mostra o preço (2,5–10 tok/s). Com 23,7 GB RAM + 6 GB VRAM, o caminho é o `k160`-like (núcleo ~11–14 GiB) mais a hierarquia Strata: hot em VRAM, resto em arena pinned, miss por PCIe.- **Trocar podagem fixa por knob**: soft REAP (`Strata-Claude Sonnet 5.5`) mantém experts frios endereçáveis — essencial para a tarefa de decompilação/binários, que é fora da calibração geral.
- **Quant misto**: experts IQ3/IQ4 + densos/attn Q8_0/Q6_K/BF16 (`FangZhang`; ppl Strata mostra o ganho de 1 bit no denso); **roteador em fp32** (`qwen38-mlx`, `mtecnic`).
- **Calibração por tarefa**: receita ≤110B (1.024 amostras) + mixes agênticos (`xlam-function-calling-60k`, SWE-smith) e, critically, um domínio "RE/decompiler" próprio, dado o achado de `c4` vs `evol-codealpaca`.
- **"Decompilador"**: copiar o padrão `qwen38-mlx`/`kimi-k3-mlx` — editar shard a shard sem materializar (interrogar a arquitetura custa 0,39 GB de RSS), recorte exato no eixo de experts (bit-idêntico a `nn.quantize`), disco em pico = 1 shard — mais isolamento de processos por fase (`mtecnic`) para não estourar a RAM no Windows.- **Roteador + rascunho**: o material não mede especulação; o transferível é o padrão "prever → DMA em segunda stream" (`Strata-Claude Sonnet 5.5`) e os testes de `qwen38-mlx` (chunked == sequencial) como portão.
- **Publicar com o protocolo `reap-eval`**: baseline posted, n≥100, Tier-1 <5%.

## 4) Hype / não serve para o nosso PC

`kimi-k3-mlx` (2,78T; menor tier ~870 GB vs teto de 512 GB — nada roda em uma máquina), `qwen38-mlx` (361–540 GB; reap75 com cos 0,8202 = over-pruning), `Strata-Claude Sonnet 5.5` 320B (pede 90 GB RAM + 4090), fallback 1–2 bit (dano literário citado; +6,2% ppl em q5_k), e abliteration rank-1 (`Strata-Claude Sonnet 5.5`): inútil para os objetivos do zylos.

— claude-sonnet-5-5 via GhostCLI · entrada 16028 / saída 8540 tokens
