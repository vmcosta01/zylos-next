<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas concretas com números (só o que está no material)

**LLM4Decompile (2403.05286v3, repo github.com/albertan017/LLM4Decompile)** — série 1,3B–33B; supera GPT-4o e Ghidra em re-executabilidade no HumanEval/ExeBench "por mais de 100%"; o variante **-Ref** (refina saída do Ghidra) dá **+16,2%** sobre o -End.
**Idioms (2502.04536v2)** — prediz código + definições de tipo (dataset Realtype): ExeBench **54,4%** vs 46,3% (LLM4Decompile) e 37,5% (Nova); ≥95% melhor no Realtype.
**ALT4Decompile (2509.14646v2)** — "Abstract Loop Tree" que re-agrupa saltos do assembly em laços C: **70,4%** de teste-pass em Decompile-Eval, **+10,6%** sobre o melhor anterior, batendo 12 baselines e resistindo a 4 ofuscações.
**ASAP (2610.06900v2)** — alinhamento contrastivo assembly↔fonte + Q-Former comprimindo features em tokens fixos; mascaramento estocástico da pseudocódigo: re-execução **64,7%→71,9%**, recompilação **91,6%→96,6%**.
**MCGD (2604.23940v2)** — validação hierárquica (parse→GCC→testes) com agentes: **84–97%** re-executabilidade em 1.641 binários; com backbone GPT-4o: **84,1% > LLM4Decompile 80,3% > SK2Decompile 73,9% > SALT4Decompile 61,8%**; 90%+ convergem em **≤2 iterações**, **$0,03–0,05**/binário.
**Rethinking Neural Decompilation (2611.02788v1)** — o gargalo é *seleção de candidatos*: token correto no top-5 em **95,6%** das posições, **pass@100 = 93%**; melhor seletor estático = perplexidade negativa (**73,3%** pass@1); seleção por execução **86,3%** pass@1 no ExeBench; com 1 época de fine-tune em ExeBench-Obfuscated (362.647 amostras OLLVM): **88,8%** pass@1 em binários ofuscados.
**When LLM Decompilers Recompile More and Preserve Less (2609.05370v2)** — Decompile-Diverge (fuzz + replay): **5,4%** dos candidatos que passam todos os testes ainda divergem (até **13%** num sistema/corpus); LLM4Decompile sobe build rate do Ghidra de **75%→90%**.
**AutoDecompiler (2606.16162v2)** — RL multi-turn com recompensas de validade/recompilação/consistência de execução/fidelidade semântica + reponderação por turno (resumo truncado, **sem números**).
**ReSource (2608.27889v1)** — 83% Top-5 de recuperação de fonte e similaridade média 0,66 (>80k pares). **Multi-View (2606.20436v1)** — prompt com Ghidra **e** RetDec melhora F1, principalmente recall, **sem treino**. **cozy (2504.00151v1)** — comparação simbólica (angr) de micro-patches por registrador/memória/efeitos. **Decompile-Bench (2505.12668v2)** — 2M pares fonte-binário, 450 GB. **YouZhi (2606.05868v1)** — transição GQA→MLA por camada: até **35%** menos degradação de PPL; +12,3% benchmark e **2,69×** concorrência (7B). **RouteMark (2508.01784v1)** — fingerprints de roteamento (RSF/RPF) por expert em MoE.

## 2) O que funciona de verdade (e o que falhou)

Atenção: **o material não contém nenhum relato

⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-sonnet-5-5 via GhostCLI · entrada 9894 / saída 3500 tokens
