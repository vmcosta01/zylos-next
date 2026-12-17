<!-- modelo: claude-opus-5-5 -->
# Decompilador — parte 1 de 2 (só material GitHub)

**Aviso de escopo:** nada neste material mede quantização 4 bits, MoE, roteador ou rascunho especulativo. Ele cobre só a ponta "decompilador". Os números abaixo são os que existem no material; onde não há medição, digo isso.

## 1) Técnicas concretas + números- **NeverD (NeverSight/NeverD, 290★, WIP):** "1:1 instruction-level lifting" com semântica escrita à mão; strict mode por padrão, instrução sem lifter lança `UnliftedInstruction` (nunca vira NOP silencioso). Uma pipeline, três saídas: `lift`→LLVM IR, `decompile`→C/Solidity/Rust, `patch`→PE/ELF/Mach-O reescrito (trampolins de seção ou overwrite in-place). Expõe `libneverd` via **API C pura**, sem o integrador linkar Capstone/LLVM/C++. Alvos PE/ELF/Mach-O em x86-64/i386/AArch64/ARM32; EVM e Solana SBF; MIPS/PPC/RISC-V "experimental". **Zero números de velocidade.**
- **rsleigh (ShaneBreazeale, 19★):** o mais alinhado ao zylos — 100% Rust, SLEIGH/P-code, **sem JVM nem Ghidra instalado**; binário pré-compilado p/ Windows x86-64 (v0.7.0). Ideias: `--agent-brief` (JSON com teto de saída: hashes, arquitetura, funções rankeadas, achados, avisos, limites e comandos de follow-up por endereço), "function cards" limitados, **cache de instruções decodificadas e SSA entre queries**, limites de decode/SSA/travessia e **deadline cooperativo** que preserva evidência parcial, e evidência em múltiplos níveis (pseudocódigo→SSA→P-code→bytes) com rótulos de confiança. Sem números de desempenho.- **keshav0045/stripped-binary (1★):** o único com avaliação rígida. Dataset de **102.513 funções** (20 projetos C × GCC/Clang × -O0/-O2); teste com **11.535** funções de 4 projetos nunca vistos (curl, nginx, libpng, http-parser). exat@1: frequência 0,1 · TF-IDF kNN 0,0 · **Qwen2.5-Coder-7B zero-shot via Ollama 1,8** (exat@5 2,4; subtoken F1 16,5). Linha Qwen2.5-Coder-1.5B + LoRA existe mas **sem números**. Funil: Ghidra achou 462.927 funções; 271.654 duplicadas, 73.506 mantiveram nome, 11.427 helpers, 3.827 (0,8%) sem símbolo. Só **0,7%** dos nomes de teste aparecem no treino.
- **dogbolt-mcp (1★):** orquestra Ghidra/Hex-Rays/BinaryNinja/angr/RetDec etc. Tabela medida num binário "tiny": Hex-Rays 3,32s/137 linhas, BinaryNinja 10,49s/86 linhas, Ghidra 46,71s/135 linhas. Cache por SHA-256 e retry em 429 (até 3×); limite 2 MB; **sobe todo binário para público**.
- **slop-reveal (2★):** modo Normal (bytes crus → LLM, sem desmontagem, rápido) vs Pessimistic (Capstone primeiro, asm estruturado por chunks, mais lento e "contexto mais limpo"); chunk padrão 200, sugere 1024 no modo Normal; cache por chunk via SHA-256.
- **Artifice (Melhem, "Does the Decompiler Lie to the Model?"):** mede se o veredito do LLM vem do comportamento do código ou de **artefatos do decompilador** (nomes recuperados, strings .rodata, `FUN_`/`DAT_`).
- **c0ral1ne/llm-decompiler (1★):** filtrar/parsar o dump do objdump para mandar só a lógica necessária — "reduz tokens significantemente" (sem número).

## 2) O que funciona na prática

Só há prova empírica em **stripped-binary**: retrieval (kNN, TF-IDF) é ~zero (0,0 exat@1); gerar nomes com LLM local de 7B funciona melhor (1,8/2,4, F1 16,5). **NeverD** declara funcionar por construção (strict mode), mas é WIP e sem medição. **ReaReverse, Decomp (readme vazio), slop-reveal, llm-decompiler, dogbolt-mcp** têm 1–4 estrelas: não há validação de usuários. Falhou/não serve: sentinel-reverse e pocket_disasm pressupõem stack que não é a nossa (item 4).

## 3) O que o zylos deve copiar/combinar


⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-opus-5-5 via GhostCLI · entrada 13673 / saída 3500 tokens
