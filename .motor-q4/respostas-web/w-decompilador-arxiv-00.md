<!-- modelo: claude-opus-5-5 -->
## 1) Técnicas com números (fonte: só abstracts arXiv)

**Observação importante:** o JSON fornecido contém **apenas abstracts do arXiv**. Não há nenhum post do r/LocalLLaMA, nem thread do Hacker News, nem README de repo com medições de usuário. Tudo abaixo é resultado *auto-declarado pelo próprio paper*.
- **LLM4Decompile** (2403.05286v3; repo `albertan017/LLM4Decompile`): série open 1,3B–33B; variantes *-End* superam GPT-4o e Ghidra em HumanEval/ExeBench por **>100% de re-executabilidade**; *-Ref* (refinar saída do Ghidra) soma **+16,2%**.
- **Rethinking Neural Decompilation** (2611.02788v1): o gargalo é *seleção*, não geração. Ground-truth está no **top-5 de previsão em 95,6%** das posições; **pass@100 = 93%** no HumanEval-Decompile. Perplexidade negativa é o melhor seletor estático (**73,3% pass@1**); seleção guiada por execução dá **86,3% pass@1** no ExeBench; com ExeBench-Obfuscated (362.647 amostras OLLVM) + 1 época de fine-tune: **88,8% pass@1** em ofuscados.
- **MCGD multi-agente** (2604.23940v2): validação hierárquica parse→GCC→testes LLM com feedback estruturado: **84–97% re-executabilidade** em 1.641 binários (RetDec/Ghidra/Angr), **+28–89 p.p.**; 84,1% vs LLM4Decompile 80,3%, SK2Decompile 73,9%, SALT4Decompile 61,8% (mesmo backbone GPT-4o); **90%+ converge em ≤2 iterações**, US$0,03–0,05/caso.
- **ASAP** (2610.06900v2): alinhamento contraste assembly-fonte + Q-Former comprimindo assembly em nº fixo de tokens: re-execução **64,7%→71,9%**, recompilação **91,6%→96,6%**.
- **ALT4Decompile** (2509.14646v2): árvore de loops alinhada a C; **70,4%** pass rate no Decompile-Eval, **+10,6%** sobre o melhor anterior, ante 12 baselines, mesmo sob 4 ofuscações.
- **Idioms/Realtype** (2502.04536v2): prever tipos de usuário — **54,4%** no ExeBench vs 46,3% (LLM4Decompile) e 37,5% (Nova).- **Decompile-Bench** (2505.12668v2): 2M pares binário-fonte (de 100M colhidos, 450GB) + eval com repositórios pós-2025.
- **Decompile-Diverge** (2609.05370v2): fuzzing revela que **5,4%** dos que passam em todos os testes fornecidos divergem (até **13%** num sistema/corpus). LLM4Decompile eleva build rate do Ghidra de **75%→90%**.- **Multi-View** (2606.20436v1): dar Ghidra+RetDec juntos melhora F1 de malicioso (sobre recall), **sem treinamento**.
- **AutoDecompiler** (2606.16162v2): RL multi-turno, recompensas de validade/recompilabilidade/consistência/execução (abstract truncado, **sem números**). **ReSource** (2608.27889v1): 83% Top-5 de recuperação, similaridade 0,66. **RouteMark** (2508.01784v1): fingerprints de roteamento MoE (RSF/RPF) para atribuição/detecção de adulteração.
## 2) O que funciona / o que falhou

Não há relato de usuário no material. Pelos próprios papers, o robusto é: **verificação por execução + seletor de candidatos** (2611.02788v1; 2604.23940v2) e **multi-view training-free** (2606.20436v1). Falhas documentadas: geração single-turn (crítica do AutoDecompiler); **compilação isolada = 0% de correção comportamental** apesar de 91–99% de compilação (2604.23940v2); confiar em "compila e passa nos testes" (5,4–13% de divergência, 2609.05370v2); gap best-sample vs saída única (2611.02788v1).

## 3) O que o zylos deveria copiar

1. **Arquitetura generate-then-select no "decompilador"**: um modelo 4-bit gera N candidatas e um verificador barato escolhe; perplexidade negativa como seletor estático é quase de graça (2611.02788v1) e cabe na 3050.
2. **Loop de ≤2 iterações** com validação em camadas (parse→GCC→testes) — MCGD prova que 2 iterações bastam (2604.23940v2). Adicione **fuzz-diff** (2609.05370v2) para não aprovar falso positivo.3. **Multi-view Ghidra+RetDec** como entrada: ganho sem treinamento (2606.20436v1).
4. **Para o Qwen4-35B-A3B 4-bit**: nada no material mede quantização MoE. O transferível é a **ideia de orçamento por camada** do YouZhi (2606.05868v1: FreqFold adaptativo por camada, −35% de degradação de PPL vs baseline uniforme) — sugerindo bits/experto não uniformes em vez de bit uniforme.
5. **Roteador/decompilador de arquivo**: usar RSF/RPF do RouteMark como sinal do roteador *e* como detecção de adulteração quando alguém reescreve o arquivo do modelo.
6. **Rascunho especulativo**: o dado de que a resposta já está no top-5 em 95,6% (2611.02788v1) é evidência *análoga*, não prova, de que reordenar/verificar vence amostrar cego.

## 4) Hype / não serve aqui- **YouZhi**: 2,69×/2,43× de concorrência medidos em **Ascend + vLLM-Ascend** — nada a ver com RTX 3050 6GB.
- **MCGD**: custos em API (US$0,03–0,05/caso, GPT-4o) — não replicável localmente como está.
- **cozy/angr** (2504.00151v1): execução simbólica é cara para um laptop.
- **ReSource**: 83% é métrica de *recuperação*, não de qualidade de código.- **Merging** (2212.09849v6, 2402.02705v2, 2310.12808v2): sem números úteis ao nosso alvo.
- **Nada no material** mede 4 bits, offload SSD+RAM+GPU, tokens/s, KLD ou PPL local. Qualquer claim de "melhor que todas as versões 4-bit" **não tem sustentação neste material**.
- Ruído: o JSON traz "surgery" teórico, avatares gaussianos e cirurgia robótica — ignorar.

— claude-opus-5-5 via GhostCLI · entrada 9894 / saída 5611 tokens
