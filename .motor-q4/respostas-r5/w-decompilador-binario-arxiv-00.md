<!-- modelo: claude-opus-5-5 -->
**Base do material:** o JSON recebido só contém resumos do arXiv (16 itens, com repetições). Não vieram r/LocalLLaMA, Hacker News nem READMEs de repositórios, então no item 2 não existe evidência de usuário e não vou fabricar.
## (1) Técnicas concretas e números (fonte entre parênteses)
- **LLM4Decompile** (2403.05286v3; github.com/albertan017/LLM4Decompile): série aberta 1.3B–33B, dois modos — `-End` (binário→C direto) e `-Ref` (refina pseudocódigo do Ghidra). `-Ref` dá **+16,2%** sobre `-End`; ganho ">100%" em re-executabilidade vs GPT-4o/Ghidra em HumanEval e ExeBench.
- **Rethinking Neural Decompilation** (2611.02788v1): o token correto está no **top-5 em 95,6%** das posições; **pass@100 = 93%** (HumanEval-Decompile); *negative perplexity* é o melhor seletor estático (**73,3% pass@1**); seleção guiada por execução chega a **86,3% pass@1** (ExeBench); 1 época em ExeBench-Obfuscated (**362.647 amostras OLLVM**) → **88,8% pass@1** em ofuscados.
- **Idioms** (2502.04536v2): predizer tipos de usuário junto do código — ExeBench **54,4%** vs 46,3% (LLM4Decompile) e 37,5% (Nova); ≥95% melhor no Realtype.- **Decompile-Diverge** (2609.05370v2): **5,4% (até 13%)** dos que passam em todos os testes divergem sob fuzzing; LLM4Decompile sobe o build rate do Ghidra de **75%→90%**.
- **MCGD multi-agente** (2604.23940v2): validação parse→GCC→testes; **84–97%** de re-executabilidade (+28–89 p.p.); 84,1% vs LLM4Decompile 80,3%, SK2 73,9%, SALT4 61,8%; **só-compilar = 0% de correção comportamental** (91–99% compilam); >90% resolvem em **≤2 iterações**; $0,03–0,05/binário.
- **ALT4Decompile** (2509.14646v2): árvore de loops alinhada ao C antes de gerar; **70,4%** em Decompile-Eval, **+10,6%** vs melhor anterior, robusto a 4 ofuscações.
- **ASAP** (2610.06900v2): alinhamento contraste assembly↔fonte + Q-Former; re-execução **64,7%→71,9%**, recompilação **91,6%→96,6%**.
- **ReSource** (2608.27889v1): níveis léxico/sintático/semântico + base de distorções; **83% Top-5**, similaridade **0,66** (80k pares).
- **STILL** (2608.26408v1): hints de STL → **28,4%** executabilidade vs 17,4% sem hint e 8,9% Ghidra cru.
- **Multi-View** (2606.20436v1): Ghidra+RetDec juntos aumentam F1 em malware (via recall); training-free.- **AutoDecompiler** (2606.16162v2): RL multi-turno com recompensa de re-execução/compilação (o resumo não traz números).- **Decompile-Bench** (2505.12668v2): 2M pares condensados de 100M, 450GB; eval com repositórios pós-2025 contra vazamento.
## (2) O que funciona na prática (e o que falhou)

Sem posts de usuários no material. O que os próprios papers reportam como falha: o gargalo real é **seleção de candidatos**, não geração (2611.02788v1); métricas de recompilabilidade **recompensam o caminho errado** e ocultam vulnerabilidades (2609.05370v2); backbones não especializados **não aproveitam** hints de STL sem adaptação leve (STILL); a alegação de que checkpoints LLM4Decompile são inadequados para ofuscados foi **refutada** (2611.02788v1).

## (3) O que o zylos deve copiar/combinar

1. **Modo `-Ref` como padrão** (2403.05286v3): com ~3B ativos em 4 bits, refinar saída de Ghidra/RetDec exige menos "adivinhação" que assembly→C puro.
2. **Dois views concatenados** (Ghidra+RetDec, 2606.20436v1) — de graça, sem treino, e os erros são parcialemente distintos.
3. **Pré-processamento determinístico antes do modelo**: ALT (2509.14646v2) e/ou hints STL (STILL) reduzem a carga que o quantizado de 4 bits receberia.4. **Loja de loops fechados de 2 iterações** no estilo MCGD (2604.23940v2): parse → GCC → teste com erro estruturado de volta; a ablação (0% com só compilação) justifica executar, e GCC roda na CPU, deixando a 3050 só com o decode.5. **Seleção barata via logits**: negative perplexity (73,3% pass@1) é praticamente gratuita. Isso casa com o **rascunho especulativo**: o modelo já tem o token certo no top-5 (95,6%), então um draft pequeno propõe e o próprio modelo verifica — e **o roteador** decide entre caminho direto vs. refino, e quantos candidatos gerar.
6. **Usar Decompile-Bench-Eval (2505.12668v2) só como avaliação**, nunca como treino, para não mentir para você mesmo.
7. Adicionar **divergência comportamental** (fuzz do corpus, 2609.05370v2) como critério próprio de "melhor que as existentes" — é onde os benchmarks atuais falham.

## (4) Hype / fora do nosso PC- **YouZhi (2606.05868v1)**: GQA→MLA, +12,3%/2,69× e +7,0%/2,43× medidos em **Ascend NPU com vLLM-Ascend** — não transferível para 3050 6 GB + RAM.
- **pass@100 = 93%** (2611.02788v1) é teto de oráculo, não caso de uso; 100 candidatos de um 35B-A3B 4-bit em 6 GB + NVMe não sai rápido.
- **Recompensas/custo de API** de MCGD ($0,03–0,05) e **RL do AutoDecompiler** (2606.16162v2) pressupõem hardware/treino que não existe no laptop.
- **Nenhum** item do corpus traz tok/s, KLD, PPL ou RAM local; logo "superar todas as existentes" só é verificável se você medir no seu box.
- **Abrir/reescrever o arquivo do modelo (GGUF)** não é coberto por nenhum papel deste material — o corpus trata binário→C, não rewriting de pesos; essa parte precisa de outra fonte.

— claude-opus-5-5 via GhostCLI · entrada 6659 / saída 5553 tokens
