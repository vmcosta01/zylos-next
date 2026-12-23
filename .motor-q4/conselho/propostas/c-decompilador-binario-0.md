<!-- modelo: claude-opus-5-5 -->
# Decompilador binário no zylos — proposta

## 1. O que fazer

O decompilador não é um modelo novo: é o nosso Qwen4-35B-A3B em 4 bits, com a tabela Engram no SSD, rodando no motor Rust (F68/F81), fazendo o trabalho que o LLM4Decompile faz — mas com três camadas que nenhum candidato publicado tem juntas:

1. **Entrada emduas visões** (padrão Multi-View): Ghidra e RetDec geram pseudocódigo da mesma função; o modelo recebe as duas e escolhe a melhor por re-execução. Se só houver uma ferramenta, o modo `-Ref` (refinar pseudocódigo) é o padrão; o modo `-End` (assembly → C direto) só entra quando não há decompilador clássico.
2. **Pré-processamento determinístico antes do modelo** (ALT4Decompile, hints STL do STILL): árvore de loops alinhada ao C e dicas de biblioteca antes de gastar tokens do modelo 4-bit. Isso reduz a carga sobre o modelo e é o que faz o modo funcionar em CPU.
3. **Laço fechado de verificação** (padrão MCGD): parse → compila → roda os testes → devolve o erro estruturado ao modelo. Só "compila" não basta: o MCGD mede 91–99% de compilação mas 0% de correção comportamental quando só se compila. O nosso critério é re-execução, não compilação.

O decompilador roda como **processo isolado** (padrão github/docs: menor privilégio, tokens separados), fora do loop de inferência, para nunca pagar I/O de SSD no caminho do decode — e respeitando a trava "um processo por vez" da RTX 3050.
## 2. De quem copiar

| Fonte | O que copiar | Licença |
|---|---|---|
| **LLM4Decompile** (arXiv 2403.05286v3, `albertan017/LLM4Decompile`) | Estrutura `-End`/`-Ref`, dataset decompile-ghidra-100k, decompile-bench | Apache-2.0 (verificar no repo) |
| **Rethinking Neural Decompilation** (arXiv 2611.02788v1) | Seleção de candidatos por logits (negative perplexity, 73,3% pass@1; execução guiada 86,3%) | arXiv || **MCGD** (arXiv 2604.23940v2) | Laço parse→GCC→teste, 84,1% vs 80,3% do LLM4Decompile | arXiv |
| **ALT4Decompile** (arXiv 2509.14646v2) | Árvore de loops alinhada ao C, 70,4% em Decompile-Eval | arXiv |
| **Idioms** (arXiv 2502.04536v2) | Predizer tipos de usuário junto do código, 54,4% no ExeBench | arXiv |
| **ASAP** (arXiv 2610.06900v2) | Alinhamento contraste assembly↔fonte, Q-Former | arXiv |
| **STILL** (arXiv 2608.26408v1) | Hints de STL, 28,4% de executabilidade | arXiv |
| **rsleigh** (v0.7.0, Rust) | Brief JSON, evidência em 4 níveis, cache de SSA | MIT (verificar) |
| **NeverD** (NeverSight, AGPL, C++20) | Lifting 1:1, `UnliftedInstruction`, saída C/LLVM IR/JSON | AGPL-3.0 |
| **LiteRT** (google-ai-edge/litert, Apache-2.0) | Referência de paridade 81.1, planejador 81.4, alarme 81.2 | Apache-2.0 |
## 3. Número esperado e contra quem

**Meta: bater o candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados CC-BY-4.0; GGUF sem tabela Engram via `--ple`; KV q8_0; **sem benchmarks no cartão**).

- **Meta de re-execução:** ≥ 86,3% pass@1 (padrão Rethinking, seleção guiada por execução) e ≥ 93% pass@100 — contra o candidato, que não publicou nenhum número.
- **Meta de compilação:** 91–99% (padrão MCGD), com correção comportamental medida por fuzzing (padrão Decompile-Diverge: 5,4% dos que passam nos testes divergem sob fuzzing).
- **Meta de ofuscação:** ≥ 88,8% pass@1 (padrão Rethinking, 1 época em ExeBench-Obfuscated).
- **Meta de tipos:** ≥ 54,4% no ExeBench (padrão Idioms).
- **Meta de custo:** ≤ US$0,05/binário (padrão MCGD), medido no PC do usuário.

## 4. Principal risco

**O gargalo é seleção, não geração.** O Rethinking mostra que o token correto está no top-5 em 95,6% das posições, mas a seleção estática só acerta 73,3% e a guiada por execução 86,3%. Se o nosso modelo 4-bit gerar candidatos bons mas o seletor escolher errado, perdemos para o candidato Fable-5 mesmo com melhor geração. Por isso o 81.2 (alarme palavra por palavra) e o 81.5 (regra justa para o rascunho) são pré-requisitos: sem eles, não sabemos se o ganho é real ou memorização (o "carrier effect" mostra que nomes e strings mudam o veredito em até 1,5/10).

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)

**Teste de paridade 81.1:** o motor Rust e o gabarito de referência rodam a mesma entrada; a primeira camada que diverge é apontada. Se o decompilador gerar código que compila mas diverge sob fuzzing (padrão Decompile-Diverge), o teste reprova — não basta compilar.

**Teste de regressão 81.2/81.3:** duas execuções da mesma versão devem dar a mesma resposta (sem sobra de conversa anterior); uma compressão exagerada de propósito deve ser reprovada pelo alarme. Se o modelo 4-bit perder mais de 7% de velocidade ou mais de 256 MB de memória, o portão reprova.

**Teste de comportamento:** 60 tarefas + 240 de regressão (padrão SelfForge), com re-execução real (compila e roda), não só "parece C".

## 6. O que roda em cada faixa de máquina

| Faixa | Configuração | O que roda ||---|---|---|
| **A** | 8 GB RAM, sem placa | Motor Rust CPU-only, Ghidra/RetDec em processo isolado, modo `-Ref` apenas, sem MTP. Tabela Engram no SSD, cache de linhas quentes. |
| **B** | 16 GB, sem placa ou placa pequena | + modo `-End` com tokenizer de 4.000 instruções (27,6% menos tokens), laço MCGD de 2 iterações. |
| **C** | 24 GB + RTX 3050 6 GB (PC do usuário) | + 81.4 (planejador de especialistas: 8 bits no roteador/atenção/compartilhado, 4 bits nos especialistas), 81.5 (rascunho MTP), 81.6 (busca automática de bits por parte). Trava "um processo por vez". |
| **D** | 32–64 GB, placa 12–24 GB | + 81.7 (agrupamento por especialista, leitura 15% mais rápida), 81.8 (arquivo atômico), treino completo com professores GhostCLI. |

## 7. Como os professores entram (GhostCLI)

- **Opus 5.5 / Fable 5.2** geram pares binário→código (SFT) com verificação por compilação e execução (padrão MCGD).
- **Destilação:** o professor é o próprio modelo vendo a resposta certa; o aluno gera sozinho (on-policy) — padrão SDS/QUASAR.
- **Sonnet / GPT-6 Astra** julgam candidatos por re-execução, não por "parece C".
- **Fable 5.2** revisa o código gerado, apontando a primeira camada que diverge (padrão 81.1).

**O que medimos para provar estado da arte:** re-execução (pass@1, pass@100), taxa de compilação, correção comportamental sob fuzzing, custo por binário, tokens/s no i5-13420H/RTX 3050, RAM/VRAM, e portões de regressão (60 + 240).## 8. Onde discordo do dossiê

1. **"Melhor sistema completo: LLM4Decompile"** — o dossiê trata o LLM4Decompile como referência única, mas o MCGD (84,1% vs 80,3%) e o ALT4Decompile (70,4%, +10,6 p.p.) mostram que a estrutura multi-agente e a árvore de loops importam mais que o modelo isolado. O nosso ganho vem da combinação, não de um único modelo.
2. **"Compilar = correto"** — o dossiê já corrige isso, mas vale reforçar: o MCGD mede 0% de correção comportamental quando só se compila. Nosso critério é re-execução, não compilação.
3. **"Nenhum número de KLD, PPL, tokens/s"** — o dossiê diz que não há medição no i5-13420H/RTX 3050. Correto, mas o 81.7 prevê 15% de ganho na leitura de 8 mil tokens; se a medição não confirmar, o item é descartado. Não prometemos velocidade sem medir.

---

*Entrada: 18.980 tokens · Saída: 5.015 tokens · Modelo: Claude Opus 5.6*

— claude-opus-5-6 via GhostCLI · entrada 10560 / saída 2330 tokens
