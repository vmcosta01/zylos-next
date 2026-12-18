<!-- modelo: claude-opus-5-5 -->
## 1) Técnicas e ideias com números
- **rsleigh** (ShaneBreazeale, Rust + SLEIGH, v0.7.0, 19★): brief JSON com teto de saída (`--agent-brief`), fatias semânticas (argumento, retorno, condição de branch) em vez de dump SSA inteiro, cache de instruções/SSA entre consultas, limites de decode/traversal + *cooperative deadline* que preserva evidência parcial, evidência em 4 níveis (pseudocódigo→SSA→P‑code→bytes) com rótulo de confiança. **Nenhum número de desempenho no readme.**
- **sentinel-reverse** (sgInnora, 86★): promete 50–200 funções/h vs 5–10 h/h do fluxo tradicional e $0 vs $500+ do IDA (claims do README); 6 templates, 4 estratégias (full_reverse, quick_decompile, security_audit, algorithm_recovery), análise iterativa guiada por confiança, "Model Voter" (majoritário/confiança ponderada/best‑of, local+nuvem), LRU cache, checkpoint por fase com `--resume`; sugere Qwen2.5‑Coder‑32B‑Instruct‑4bit.- **fnname** (keshav0045/stripped-binary) — único benchmark real do lote: 102.513 funções (20 projetos C × GCC/Clang × -O0/-O2), teste de 11.535 em 4 projetos nunca vistos. exact@1: prior de frequência 0,1; TF‑IDF kNN 0,0; **Qwen2.5‑Coder‑7B zero‑shot local (Ollama) 1,8** (exact@5 2,4; F1 de subtoken 16,5). Só 0,7% dos nomes de teste aparecem no treino.
- **dogbolt-mcp** (kadohack12, 1★): Hex‑Rays 3,32 s/137 linhas, BinaryNinja 10,49 s/86, Ghidra 46,71 s/135; cache por SHA256, retry em 429 (3 tentativas), limite 2 MB, uploads públicos.
- **slop-reveal** (2★): modo "normal" (hex cru→LLM) vs `--pessimistic` (Capstone→asm em chunks); `--chunk-size` padrão 200, sugere 1024 no modo normal; cache SHA256; saída C/C++/Rust/Python; provedor Ollama local.
- **NeverD** (NeverSight, 290★, WIP, AGPL, C++20): lifting 1:1 escrito à mão, **strict mode por padrão** (instrução sem lifter lança `UnliftedInstruction`, nunca é pulada/adivinhada/NOP), API C pura com erros determinísticos e saída C/LLVM IR/JSON, `patch --relink`, execução convidada via Unicorn/KVM/**WHP no Windows**/HVF.
- **Artifice** (stillnotadam, 1★): paper *"Does the Decompiler Lie to the Model?"* — mede se o veredito do LLM vem do comportamento ou de artefatos (nomes recuperados, strings `.rodata`, `FUN_/DAT_`); logs por chamada e CVEs reais.
## 2) O que funciona / o que falha

Nesta parte **não há** posts do r/LocalLLaMA nem do Hacker News; o único retorno empírico é o fnname e os tempos do dogbolt. Falhas explícitas: kNN e prior de frequência ≈ 0 (para o `altsvc_free` do curl, o kNN responde `hi_free`, `uv__free`); e mesmo o zero‑shot do 7B fica em 1,8% exact@1. sentinel-reverse exige macOS Apple Silicon + MLX; pocket_disasm exige IDA/IDALib com licença separada (default 8 workers, ajustável 1–128); Kelsidavis/Decomp e c0ral1ne têm readme vazio/1★.
## 3) O que o zylos deve copiar/combinar

- **rsleigh como núcleo**: é Rust puro, tem binário pronto para Windows x86‑64 e roda sem JVM/Ghidra — a única base que casa com o stack do zylos.
- **Rigor do NeverD**: strict mode + erros determinísticos + JSON estruturado impedem que o "decompilador" invente instrução; WHP resolve guest execution no Windows.
- **Empilhamento**: rsleigh (evidência determinística e limitada) → roteador → LLM, com chunking e cache SHA256 do slop‑reveal para caber nos 6 GB de VRAM sem estourar contexto.
- **Do sentinel-reverse**: o Model Voter + rodadas por confiança é literalmente o par roteador/descarte do rascunho especulativo; o `--resume` por fase poupa horas de trabalho.
- **Do fnname**: normalização (FUN_1/DAT_1/FUNC/ADDR), split por projeto e dedupe entre projetos — o mesmo esquema serve para treinar o roteador com rótulos grátis do `.symtab`.
- **Do Artifice**: medir ancoragem em artefato é diferencial; um modelo 4‑bit amplifica esse viés.
- Aviso: nada deste material mede KLD, PPL ou tok/s; isso deve estar na parte 2.

## 4) Hype / não serve para o nosso PC

50–200 funções/h e "$0 vs $500+" são marketing de README, sem metodologia. MLX/MPS é Apple Silicon: inútil num i5‑13420H + RTX 3050. As sugestões de modelos do sentinel-reverse (32B/70B 4‑bit MLX) não cabem em 6 GB. dogbolt é público e limitado a 2 MB — não serve para binário sensível. pocket_disasm com 8–128 workers IDALib devora os 23,7 GB de RAM e ainda exige licença: no máximo 1–2, ou zero. Repos de 1–2★ com readme vazio: ignorar.

— claude-opus-5-5 via GhostCLI · entrada 14128 / saída 7905 tokens
