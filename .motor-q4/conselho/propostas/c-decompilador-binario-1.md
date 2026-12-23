<!-- modelo: gpt-6-astra -->
# Decompilador binário no zylos — proposta

## 1. O que fazer

Um decompilador em Rust, fora do loop de inferência, que recebe um binário x86-64 (e depois ARM) e devolve código-fonte legível, verificado. A arquitetura tem três camadas, e o modelo de linguagem só entra na terceira:

1. **Camada determinística (sem LLM):** desmontar com Capstone, levantar para um IR próprio (estilo NeverD: instrução sem lifter é erro, nunca é pulada), recuperar fluxo de controle e tipos. Custo <20 ms por função típica. Isso é o que roda em todas as faixas de máquina.
2. **Camada de refinamento:** o Qwen4-35B-A3B em 4 bits, no modo `-Ref` — ele não gera C do zero, ele refina o pseudocódigo da camada 1. É o padrão LLM4Decompile: o `-Ref` supera o `-End` em +16,2% de re-executabilidade. Pré-processamento determinístico (árvore de loops alinhada ao C, hints de STL) reduz a carga sobre o modelo 4-bit.
3. **Camada de verificação:** recompilar o C gerado e rodar os testes. Compilar não basta — o MCGD mede 91–99% de taxa de compilação mas só 0% de correção comportamental quando só se compila. O critério é execução, não compilação.

O decompilador é um processo isolado, sem compartilhar memória com o runtime do modelo (trava "um processo por vez" da RTX 3050, que já deu tela azul). O grafo de chamadas vai para SQLite fora da RAM.

## 2. De quem copiar

- **LLM4Decompile** (arXiv 2403.05286v3, repo `albertan017/LLM4Decompile`, Apache-2.0): o padrão `-End`/`-Ref` e a base de referência. É a única série aberta com os dois modos medidos.
- **NeverD** (NeverSight, C++20, AGPL): o modelo de levantamento 1:1 — strict mode, saída C/LLVM IR/JSON. Copiar a ideia, não o código (AGPL é pesado para o zylos; reescrever em Rust).
- **rsleigh** (Rust + SLEIGH, v0.7.0): a prova de que dá para fazer em Rust puro, sem JVM/Ghidra, com evidência em 4 níveis (pseudocódigo → SSA → P-code → bytes) e cache de instruções/SSA. É o ponto de partida mais próximo do nosso motor.
- **ALT4Decompile** (arXiv 2509.14646v2): alinhar a árvore de loops ao C antes de gerar — +10,6 p.p. sobre o melhor anterior.- **MCGD** (arXiv 2604.23940v2): o laço de 2 iterações parse→GCC→teste com erro estruturado de volta. Custo US$0,03–0,05/binário.
- **Idioms** (arXiv 2502.04536v2): prever tipos de usuário junto do código — 54,4% no ExeBench vs 46,3% do LLM4Decompile.
- **LiteRT / F81** (Google, Apache 2.0): o gabarito em Rust (81.1) para conferir o motor, o planejador de colocação de especialistas (81.4), a regra justa do rascunho (81.5) e a busca automática de bits por parte (81.6).

## 3. Números esperados e contra quem

Alvo: **superar o candidato Fable-5** (`banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF`, Apache-2.0, LoRA BF16 rank 32, 1 época, roteadores congelados, sem benchmarks no cartão). Ele é o ponto de partida, não o teto.
Nossos números-alvo, medidos no PC do usuário (i5-13420H, 23,7 GB, RTX 3050 6 GB):

- **Re-executabilidade pass@1 ≥ 86,3%** (padrão Rethinking Neural Decompilation, 2611.02788v1, seleção guiada por execução) — contra 80,3% do LLM4Decompile e 84,1% do MCGD.- **Pass@100 = 93%** no HumanEval-Decompile (mesmo trabalho).
- **88,8% pass@1** em ofuscados (ExeBench-Obfuscated, 1 época) — o gargalo é seleção de candidatos, não geração.
- **70,4%** em Decompile-Eval (padrão ALT4Decompile, +10,6 p.p. sobre o melhor anterior).
- **54,4%** em tipos de usuário no ExeBench (padrão Idioms).
- **Custo ≤ US$0,05/binário** (padrão MCGD), com >90% resolvendo em ≤2 iterações.
O que nos diferencia do Fable-5: **vários professores** (Opus, Fable, Sonnet, GPT-6 Astra), **dados em português**, **mais tensores treinados** (não só atenção + GatedDeltaNet + especialista compartilhado), e **avaliação publicada** — o Fable-5 não tem nenhum benchmark no cartão.

## 4. Principal risco

**O modelo 4-bit alucina tipos e nomes.** O "carrier effect" (paper de 2026, Juliet v1.3, Ghidra 12.2) mostra que nomes e strings mudam o veredito em até 1,5/10, e o modelo frontier recusa 27% dos prompts decompilados (77% quando stripped). O decompilador de 4 bits amplifica isso. Mitigação: a camada determinística (81.1) fixa o esqueleto; o modelo só refina nomes e tipos; a verificação por execução é o juiz final. Se a verificação falhar, o candidato volta para a camada 1 — nunca sai código não testado.

## 5. Como provar na bancada

Critério que falharia se o trabalho estivesse errado: **re-executabilidade, não compilação.** Um binário só conta como decompilado se o C gerado, recompilado com GCC e executado, produzir a mesma saída que o binário original em testes de entrada variados (incluindo fuzzing — o Decompile-Diverge mostra que 5,4% (até 13%) dos que passam em todos os testes divergem sob fuzzing). Portões: 60 tarefas + 240 de regressão (padrão SelfForge). Se a taxa de compilação for alta mas a re-executabilidade cair abaixo de 86,3%, o trabalho está errado — é o padrão MCGD, não uma opinião.

## 6. O que roda em cada faixa de máquina

| Faixa | O que roda |
|---|---|
| **A — 8 GB RAM, sem placa** | Camada 1 (Capstone + rsleigh-style) + Qwen4 em 4 bits só na CPU, com a tabela Engram no SSD. Sem GPU, sem rascunho especulativo. Velocidade: ~5–10 tok/s. |
| **B — 16 GB, sem placa ou placa pequena** | Camada 1 + Qwen4 4-bit com 81.6 (busca automática de bits por parte) e 81.5 (regra justa do rascunho). Placa pequena só para a camada de refinamento. |
| **C — 24 GB + RTX 3050 6 GB (PC do usuário)** | Tudo: camada 1 + Qwen4 4-bit com 81.1 (gabarito), 81.4 (planejador de colocação), 81.5 (rascunho), 81.6 (busca de bits), 81.8 (arquivo que não se estraga). Processo isolado, um por vez. |
| **D — 32–64 GB, placa 12–24 GB** | Tudo da C + MTP (cabeça de previsão) ativa, LoRA rank 64, e o laço SelfForge completo (gerar → julgar → treinar) sem nuvem. |

## Como os professores entram (GhostCLI)
- **Gerar dados:** Opus 5.5 e Fable 5.2 geram pares binário→código (SFT), com verificação por compilação e execução (padrão MCGD).
- **Destilar:** o professor é o próprio modelo vendo a resposta certa; o aluno gera sozinho (on-policy) — padrão SDS/QUASAR.
- **Julgar:** Sonnet e GPT-6 Astra julgam candidatos por re-executabilidade (recompilar e rodar), não por "parece C".
- **Revisar:** Fable 5.2 revisa o código gerado, apontando a primeira camada que diverge (padrão 81.1).

## O que medimos para provar estado da arte

Re-executabilidade (pass@1, pass@100), taxa de compilação, correção comportamental sob fuzzing, custo por binário, tokens/s no i5-13420H/RTX 3050, RAM/VRAM, e portões de regressão (60 tarefas + 240 de regressão, padrão SelfForge).

— gpt-6.3-astra via GhostCLI · entrada 10461 / saída 2101 tokens
