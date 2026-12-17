<!-- modelo: claude-fable-5.2 -->
## 1) Técnicas concretas no material (com números)
**albertan017/LLM4Decompile (7.369★)** — a base do campo:
- Dois modos: **-End** (binário→C direto) e **-Ref** (refina pseudo-código do Ghidra; V2 treinada com 2 B de tokens; a 22B-V2 supera a 6.7B-V1.5 em **+40,1%**).
- **-9B-v2** (Yi-Coder-9B): **re-executabilidade 0,6494** no benchmark Decompile.- **V1.5**: 15 B tokens, **4.096 tokens** de contexto máximo, "over 100% de improvement".
- **6.7b-uo** (sem saber O0–O3): re-executabilidade **~0,219**.
- **decompile-ghidra-100k**: treino em **~3,5 h num A100 40G**, custo **<US$20**, re-executabilidade **0,26** — recipe barata e replicável.- **decompile-bench**: 2 M de pares binário-fonte (2025-05-20) + 70 k de avaliação.
- **SK²Decompile** (2025-10-04): **duas fases** — *Skeleton* (recuperação de estrutura) e *Skin* (nomeação de identificadores), com modelos de **6,7 B** separados.**kiritoAlex/Assembly-Tokenizer** (12★) — vocabulário BPE de 4.000 tokens de assembly (sentencepiece, `vocab_size=4000`, `add_dummy_prefix=false`, byte-fallback), mesclado ao tokenizer do Llama (33.892 tokens após dedup). Medido em 1 M de instruções: **12.799.198 → 9.266.896 tokens = +27,60% de eficiência**; preserva `endbr`/`callq` inteiros que o tokenizer da LLM4Binary quebra em `end`+`br`.
**ShaneBreazeale/rsleigh (19★)** — SLEIGH **100% em Rust**, sem JVM/Ghidra, com `--agent-brief` (hashes, arquitetura, funções ranqueadas, limites de saída), *bounded function cards*, slicing, cache de instruções/SSA e **limites de deadline que preservam evidência parcial**. Binário pré-compilado para **Windows x86-64**.

**Lemu777/react-decompile** — pilha de 5 camadas: L0 autopilot (checkpoint, escrita a disco a cada passo), L1 ReAct, L2 swarm (DAG + blackboard), L3 decompilação, L4 anything2rust (baseline de comportamento → transpilação → red/blue). Tabela de pesos: **1,3 B = 2,69 GB; 6,7 B = 13,48 GB; 9 B = 17,66 GB; 22 B = 44,50 GB; 33 B = 66,69 GB**.
**OlegH94/BinScan** — Ghidra headless → angr (GraphML) → YARA/Semgrep/cwe_checker → AFL++ (QEMU) → SARIF/HTML. Em 142 binários Juliet (CWE-121), 146 fraquezas: **114/146 (78%)** na função certa, **100/142 (70%)** na linha exata, 2 falsos positivos. Conclusão da tese: o limite é **a informação perdida na pseudo-código**.**AJSuddu15243/Polycotulus** — GRPO com **recompensa de execução** em ExeBench randomizado (protótipo `train.py`, verificador incompleto).
## 2) O que funciona de verdade vs. o que falhouFunciona: o caminho **Ghidra/front-end → refinar com LLM** (o ganho de 40,1% da Ref é o maior número do material), re-executabilidade como métrica objetiva, e rsleigh como front-end leve em Rust no Windows. Falha/parou: kiritoAlex tem "In progress" (LoRA) e "Todo" (fine-tune de decompilação); Polycotulus tem verificador "still in progress"; seis repos estão **vazios** (KingKratus, Taylor-eOS, BigBroes/ARM, blend-tea, alisyyed MCP). E o LLM4Decompile cobre só **Linux x86_64, GCC O0–O3** — nosso alvo (Windows/MSVC) é lacuna real. *Nota: o material enviado só contém GitHub; não há posts do r/LocalLLaMA, HN nem arXiv, logo não há números de KLD/PPL/RAM aqui.*

## 3) O que o zylos deve copiar/combinar

1. **SK²Decompile em duas fases** (Skeleton → Skin): com ~3 B ativos em 4 bits, um passe único não sustenta estrutura + nomeação; dividir deixa cada fase pequena e cacheável.
2. **Métrica = re-executabilidade** (alvo: bater 0,6494 do 9B-v2; piso: 0,219 do uo e 0,26 do ghidra-100k) e **reward de execução via GRPO** (Polycotulus). Barato, automático, comparável.
3. **rsleigh como front-end nativo**: zero JVM, binário Windows, *bounded cards* + *deadline com evidência parcial* + cache — exatamente o que permite SSD+RAM+GPU juntos sem travar, e dá ao roteador entrada ranqueada e delimitada (contexto pequeno = KV cache pequeno).
4. **L0/L4 do react-decompile**: checkpoint por passo e baseline comportamental red/blue para jobs longos em laptop.
5. **BinScan**: manter o LLM **isolado** dos determinísticos (nunca misturar saída probabilística com resultados determinísticos) e usar 78%/70% como régua a superar.
6. **Para "reescrever o arquivo do modelo"**: copiar o padrão de manifest + sha256 por arquivo/volume do react-decompile e o parser/decoder gerado em Rust do rsleigh.

## 4) Hype / não serve para este PC

- **22 B (44,50 GB) e 33 B (66,69 GB)**: impossíveis em 23,7 GB de RAM + 6 GB de VRAM. Realisticamente **1,3 B (2,69 GB)** e no máximo um *Ref* quantizado de ~6,7 B com offload de Experts.
- **decompile-bench de 2 M de pares** e treino em **A100 40G**: não é nosso hardware; usar só como referência de escala.
- **Novo tokenizer BPE (+27,60%)**: matematicamente ótimo, mas exige re-treinar embeddings — inviável sobre um 4-bit já quantizado, e o próprio repo parou em LoRA.
- **Swarm multi-agente (L2) e Unlimited-SVG (6,69 GB)**: paralelismo multiplica KV cache; SVG de UI está fora do alvo.
- **"24/7 Cloud MCP" (alisyyed)**: não é local e o README está vazio.

— claude-fable-5.2 via GhostCLI · entrada 9801 / saída 4407 tokens
