<!-- modelo: claude-opus-5-5 -->
# Kernels para o nosso Qwen4-35B-A3B em 4 bits

## 1. O que fazer

Não comprar kernel pronto. Construir o motor em Rust com **três caminhos de cálculo**, cada um medido no PC real (i5-13420H AVX2, RTX 3050 6 GB sm_86, 23,7 GB de RAM, SSD NVMe, Windows 11):

1. **CPU AVX2 (decode):** GEMV dequantizando na hora, com `dpbusd` (VNNI) para INT4→INT8, e `topKSubset` com `_mm256_max_ps` em blocos de 8 — o padrão do MNN. O gargalo é mover pesos, não calcular: prefetch de experts na segunda stream vale mais que kernel mais rápido.2. **GPU sm_86 (prefill e experts quentes):** GEMV de warp com WMMA FP16, tile 32×64 (16×8 threads) se `T*K ≥ 8*E`, senão 8×32; K em blocos de 16; layout local `[K, N+1]`. CUDA Graph só com B==1 e 1≤T≤6, com 2 warmups em stream lateral e `clone_state()` → capture → `restore_state()`. Prefill em chunks de 512, com `logits_mode="none"` em todos exceto o último — nunca materializa logits do vocabulário nos 6 GB.
3. **SSD→RAM→GPU (experts frios + tabela Engram de ~20 B):** planejador 81.4 decide antes de carregar o que fica na placa, com folga de 512 MB e custo de trazer da RAM a cada uso. A tabela Engram fica no SSD, lida sob demanda com cache das linhas mais usadas.

Ordem: **81.1 primeiro** (gabarito lento em Rust, erro máximo pré-definido, aponta a primeira camada que diverge), depois **81.2 e 81.3** (alarmes de piora e conversa limpa), depois **81.4 e 81.8** junto com o motor, e por fim **81.7, 81.5 e 81.6** — cada um só continua se a medição no PC confirmar ganho. Ganho de velocidade só conta se a medição no PC confirmar; números de outros hardwares são ponto de partida, não promessa.
## 2. De quem copiar

| Fonte | O que copiar | Licença |
|---|---|---|
| **llama.cpp** (github.com/ggerganov/llama.cpp) | Gabarito de paridade, `--ple` (Engram), `-ot per_layer_token_embd=CPU`, `-lm mmap -lzm on`, `-ctk/-ctv q8_0`, `--spec-type draft-mtp`, `--lora-scaled`, `test-backend-ops.cpp`, `imatrix` | MIT |
| **MNN** (github.com/alibaba/MNN) | GEMV WMMA sm_86, máscara por shape com cache (`kMaxEntries = 8`), `BlockDiagonal` + `uniformBoundaries()` para varlen/chunked prefill | Apache-2.0 |
| **PowerInfer** | `dpbusd` AVX2 para o caminho CPU | (verificar no repo) |
| **LiteRT** (google-ai-edge/litert, bb5f52c3) | Referências de conferência do Qwen4 (`*_reference.h`, `ple_tail.h`), `moe_placement.h`, `persistent_weight_cache.cc` | Apache 2.0 |
| **loopy** (itsthecsguy/loopy) | Segunda referência de paridade, especificação completa do Qwen4-35B-A3B | MIT/Apache |
| **qvac-grid** (tetherto/qvac-grid) | Segunda fonte independente: PLE, QSA, Gated DeltaNet, MTP | Apache-2.0 |
| **dynamic-engram-engine** (marcin-titkin) | Threads passivas (7,3–7,7 tok/s vs. modo que gira), interface de backend isolando AVX2/VNNI | Apache-2.0 |

## 3. Número esperado e contra qual variante publicada

**Contra o candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados CC-BY-4.0; GGUF sem Engram, via `--ple`; KV q8_0; **sem benchmarks no cartão**):
- **Qualidade:** ele não tem número publicado — nosso portão é **GPQA-Diamond ≥ 81,8%** (o Q4_K_M do Qwen4 empata com o original) e **Terminal-Bench 2.1 ≥ 77,1%** (Swift-Qwen4, com 48% menos tokens), medidos no nosso PC.
- **Velocidade:** alvo **≥ 15% mais rápido no prefill de 8 mil tokens** (81.7) e **decode com 81.5 decidindo ligar/desligar o rascunho pela velocidade, não pela taxa de aceitação** (86% de aproveitamento ainda deixou o motor mais lento na CPU).
- **Memória:** plano 81.4 dentro da folga de 512 MB, uso real no máximo 10% diferente do previsto.

## 4. Principal risco
**Nenhum número foi medido no PC-alvo.** Todos os números do material vêm de RTX 4090/5090, H100, B200, A100, Apple M4/M5, EPYC 9555 e de um i5-12490F com RTX 3060 8 GB. O kernel AVX2 isolado rende 8,1–9,3×, mas só 2,4–5,2% no fim a fim — se o scheduler SSD→RAM→GPU não for medido no i5-13420H + 3050, o motor pode ser rápido no papel e lento na prática. Segundo risco: a tabela Engram de ~20 B (~10 GB a 4 bits) só na camada 2 — o cache de linhas mais usadas é hipótese, não medição.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)

1. **81.1:** gabarito Rust lento vs. motor rápido na mesma entrada — erro máximo pré-definido (o Google usa 0,001 nas contas de precisão normal); um erro posto de propósito deve ser apontado na camada certa.2. **81.2:** comparar a lista das 32 próximas palavras antes/depois de cada mudança. Reprova se a lista muda além do limite, se o texto se separa antes da oitava palavra, se entra em repetição, se a velocidade cai mais de 7% ou se a memória cresce mais de 256 MB.
3. **81.3:** mesma pergunta em duas conversas seguidas, sem fechar o programa — a segunda resposta deve ser idêntica; se não for, sobrou algo da primeira.
4. **81.4:** nenhum plano simulado invade a folga de 512 MB; uso real no PC no máximo 10% diferente do previsto.
5. **81.5:** 20 perguntas repetidas na mesma versão não disparam alarme; uma piora de 10 pontos posta de propósito dispara.6. **81.6:** receita de bits muda menos as respostas que o 4 bits por igual, medida pelo 81.2, com o arquivo no máximo 10% maior.7. **81.7:** leitura de 8 mil palavras pelo menos 15% mais rápida no PC, com as mesmas respostas.
8. **81.8:** interromper a gravação em vários pontos, inclusive na troca, sempre deixa um arquivo inteiro e utilizável.

## 6. O que roda em cada faixa de máquina

| Faixa | O que roda |
|---|---|
| **(A) 8 GB de RAM, sem placa** | Só CPU AVX2, experts em 4 bits no SSD, Engram no SSD com cache pequeno. Decode lento, mas funcional. |
| **(B) 16 GB sem placa ou placa pequena** | CPU AVX2 + experts quentes em RAM; placa pequena só para prefill de chunks. |
| **(C) 24 GB + placa de 6 GB (PC do usuário)** | Planejador 81.4: experts quentes na 3050, frios na RAM, Engram no SSD. CUDA Graph B==1, 1≤T≤6. |
| **(D) 32–64 GB, placa de 12–24 GB** | Mais experts residentes na placa, KV q8_0 maior, prefill em chunks de 512 sem derramar para Shared GPU Memory. |
## Professores GhostCLI e como vencer o candidato

- **Gerar dados:** Opus e Fable geram traços de codificação e debugging (como o `fable-5-coding-and-debugging-traces` do candidato); Sonnet gera dados de português e ferramentas.
- **Destilar:** professor gera a resposta, aluno aprende imitando (Etapa A/B); vários professores, não um só.
- **Julgar:** juiz cego com nota média (32 vitórias, média 7,07 vs 24, média 6,77) e teste de contaminação de idioma (300 perguntas JA + 27 estrangeiras).
- **Revisar:** Sonnet e GPT-6 revisam código e prompts.

**Como fazemos melhor que ele:** (1) nossos próprios traços via GhostCLI, vários professores; (2) destilação multi-professor com juízes independentes; (3) português como portão (corpus dourado 68.1); (4) mais tensores treinados — além de atenção + GatedDeltaNet + especialista compartilhado, descongelamos o roteador e treinamos a tabela Engram; (5) avaliação publicada — ele tem "SEM benchmarks no cartão"; nós publicamos GPQA, Terminal-Bench e tok/s no PC real.
## Discordo do dossiê em um ponto

O dossiê trata o **NVFP4 como futuro** e o **MTP como rende**. Discordo: na 3050 (sm_86) o NVFP4 roda só com ativações Q8 — só compactação de pesos, sem tensor core; o ganho real vem de INT4/AVX2. E o MTP só rende com cabeça treinada (QUASAR: 83% de aceitação, 3,46 tokens/passo; llama.cpp: zero ganho com a cabeça do modelo). Por isso a 81.5 mede aceitação antes de ligar/desligar — a velocidade decide, não a taxa.

— claude-opus-5-6 via GhostCLI

— claude-opus-5-6 via GhostCLI · entrada 14250 / saída 2380 tokens
