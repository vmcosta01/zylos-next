<!-- modelo: claude-opus-5-5 -->
# Avaliação — o nosso Qwen4-35B-A3B em 4 bits

## 1. O que fazer

A avaliação não é um relatório: é um **gabarito em Rust (81.1)** que roda ao lado do motor rápido e aponta a primeira camada errada, mais um **alarme palavra por palavra (81.2)** que compara as 32 próximas palavras antes e depois de cada mudança. Sem isso, KLD e perplexidade medem o resultado final, não onde quebrou. Em cima disso, três camadas de prova:

1. **Fidelidade de compressão** — KLD e top-1 contra o BF16, por tensor e por camada, com o piso de ruído como trava: BF16 contra si mesmo dá KLD 0,0149 e top-1 95,20% [MEDIDO]. Diferença abaixo disso é ruído, não vitória.
2. **Qualidade real** — benchmarks downstream (GSM8K, MMLU, HumanEval+, BFCL, GPQA-Diamond, AIME) com intervalo de confiança 95% e teste pareado (McNemar), sempre com o corpus declarado junto do número.
3. **PC real** — tok/s de prefill e decode, TTFT, pico de RAM/VRAM, processo fresco, estado térmico controlado. Ganho de velocidade só conta se a medição no i5-13420H + RTX 3050 6 GB confirmar; números de 3090/4090/5090 são ponto de partida, não promessa.

O candidato prioritário `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` entra no top-5 como referência de destilação, não de compressão: LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados CC-BY-4.0, GGUF sem a tabela Engram (via `--ple`), KV q8_0 — e **sem nenhum benchmark no cartão**. Para fazê-lo melhor: nossos próprios traces via GhostCLI, vários professores, eixo de português, mais tensores treinados (não só os três) e avaliação publicada.

## 2. De quem copiar

- **QUASAR-QAT** (Apache-2.0) — destilação de quantização, escolha de corte por grupo de 128 pesos. Em 4 bits a vantagem sobre métodos comuns é pequena (Qwen3-4B: 41,0 vs 41,1); em 2–3 bits é grande. No Gemma-4 pequeno em GGUF 4 bits: metade do erro do QAT oficial do Google. Na ficha do Qwen4, o Q4_K_M deles empata com o original no GPQA (81,8%) [ALEGADO]. Falta no código deles: especialistas e roteador do MoE — é o que estendemos.
- **LiteRT do Google** (Apache 2.0, commit bb5f52c3) — as contas de referência do Qwen4 em `vendors/nvidia/trtllm/*_reference.h`, `ple_tail.h`, `tools/qwen4_artifact.cc` viram o gabarito 81.1; `benchmark/guard` vira o alarme 81.2; `compiler/moe_placement.h` vira o planejador 81.4; `litert_quantizer/.../auto_quant` vira a busca de bits 81.6; `persistent_weight_cache.cc` vira o arquivo que não se estraga 81.8.
- **SDS** (arXiv 2608.07935) — destilação on-policy: mantém 93% da nota em matemática difícil após treinar outra tarefa (treino comum: 53%).
- **AES** (arXiv 2611.11901) — metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto).
- **SelfForge** — laço de auto-melhoria com portão: Gen-3.2 189/240 contra 174/240 do original, zero regressões; LoRA rank 64 (889 MB).
- **DFlash** (arXiv 2602.06036) — rascunho em bloco: block=16, 1116,3 tok/s no MATH500 (3,61x sobre 309,3) em 1× B200 bf16. Referência de velocidade, não de método para CPU.
- **d3** (vllm-sr/d3, Apache-2.0) — Decision Index 66,3, primeiro no board oficial; modelo de decisão a imitar na bancada de roteamento.

## 3. Número esperado e contra qual variante

**Contra o Yanyun233 Q4-Mixed (PLE-Q8)** — o teto de qualidade publicado: KLD 0,00746–0,01177 por domínio, top-1 92,02–98,61%, BFCL 92,00%, HumanEval+ 89,02% [MEDIDO]. Nosso alvo: **KLD ≤ 0,01 e top-1 ≥ 95%** no protocolo de 64 janelas × 512 tokens, logits fp32 — ou seja, bater o teto no eixo de compressão, não só no de destilação.

**Contra o QUASAR-QAT Q4_K_M** — KLD 0,0554 (Wiki-512) / 0,0367 (Wiki-2048) / 0,0345 (Chat), top-1 94,76% [MEDIDO]. Nosso alvo: **KLD ≤ 0,04** no chat e **PPL ≤ 1,01× do BF16**, com a política mista (8 bits no roteador/atenção/compartilhado, 4 bits nos especialistas) e a busca automática de bits por parte (81.6) — o que o Q4_K_M uniforme não faz.

**Contra o candidato Fable-5** — ele não tem números; nosso alvo é publicar os dele e os nossos no mesmo protocolo, e ganhar em português e em mais tensores treinados.

## 4. Principal risco
**A tabela Engram (~20,5B parâmetros, ~10 GB a 4 bits, só na camada 2) estourar os 23,7 GB de RAM e travar o PC por paging.** A aritmética já mostra que 56,8B × ~4 bits ≈ 28 GB não cabe em RAM. Se o cache de linhas mais usadas crescer sem teto, o sistema pagina e a leitura do SSD vira gargalo. Mitigação: 81.4 com folga de 512 MB reservada, cache com teto fixo, e medição de pico de RAM/VRAM em processo fresco antes de qualquer promessa de velocidade.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)
1. **81.1 — gabarito:** motor e gabarito rodam a mesma entrada; um erro posto de propósito é apontado na camada certa. Se o teste não aponta a camada, o gabarito está errado, não o motor.
2. **81.2 — alarme:** duas execuções da mesma versão passam sem aviso; uma compressão exagerada de propósito é reprovada. Se a compressão exagerada passar, o alarme não mede nada.
3. **81.3 — conversa limpa:** a mesma pergunta em duas conversas seguidas, sem fechar o programa, dá a mesma resposta. Se a segunda sair diferente, sobrou estado da primeira.4. **81.5 — rascunho:** 20 perguntas repetidas na mesma versão não disparam alarme; uma piora de 10 pontos posta de propósito dispara. Só ligar o rascunho se a queda passar de 5 pontos ou da variação normal, o que for maior — porque na CPU, com 86% de aceitação, o rascunho deixou o modelo mais lento.
5. **81.8 — arquivo:** interromper a gravação em vários pontos, inclusive na hora da troca, sempre deixa um arquivo inteiro e utilizável.
6. **81.4 — planejador:** nenhum plano simulado invade a folga; no PC, o uso real da placa fica no máximo 10% diferente do previsto.
7. **81.7 — leitura longa:** leitura de 8 mil palavras pelo menos 15% mais rápida no PC real, com as mesmas respostas. Se não mostrar ganho, o item é descartado.

## 6. O que roda em cada faixa de máquina
- **(A) 8 GB de RAM sem placa:** só o núcleo MoE em 4 bits com a tabela Engram no SSD, sem cache quente; leitura lenta, mas funcional. O motor usa o gabarito 81.1 para validar antes de qualquer conversa.
- **(B) 16 GB sem placa ou placa pequena:** núcleo + Engram com cache limitado; especialistas em 4 bits, roteador/atenção/compartilhado em 8 bits. Sem rascunho MTP por padrão — só se o 81.5 aprovar na medição.
- **(C) 24 GB + placa de 6 GB (o PC do usuário):** o alvo. Planejador 81.4 decide quais especialistas vão para a placa, sempre com folga de 512 MB; um processo por vez (trava, por causa da tela azul); Engram no SSD com cache de linhas quentes; MTP como primeiro rascunhador, sujeito ao 81.5.
- **(D) Máquinas maiores (32–64 GB, placa de 12–24 GB):** tudo em RAM/VRAM, sem streaming; a busca de bits 81.6 pode subir alguns tensores para 8 bits sem custo de velocidade; MTP e DFlash em bloco entram como padrão, medidos.
## Discordo do dossiê em dois pontos1. **"Melhor que todas as variantes" é promessa, não medição.** Nenhum cartão traz KLD/PPL/benchmark completo medido no hardware do usuário. O piso de ruído (BF16 vs BF16: KLD 0,0149, top-1 95,20%) mostra que diferenças abaixo disso são ilusão. Por isso o alvo é bater o Yanyun233 (KLD ≤ 0,01) e o QUASAR (KLD ≤ 0,04), não "todas".
2. **Velocidade do MTP: 83% de aceitação (QUASAR) vs 0,42–0,50 (hoodllm).** Ambos certos: o primeiro é aceitação de token, o segundo é fração de passos com aceitação. Não confundir — e na CPU, aceitação alta não garante ganho (81.5).

## Como cada professor entra (GhostCLI)
| Professor | Papel | Métrica de prova ||---|---|---|
| **Opus 5.5** | Gerar dados de decisão/roteamento, revisar traces | AUROC/recall no corte (CLINC150+OOS, JBB) |
| **Fable 5.2** | Gerar traces de código, julgar qualidade | HumanEval+, BFCL, KLD vs BF16 |
| **Sonnet 5.5** | Gerar dados de português, julgar fluência | PPL em PT, taxa de vazamento de idioma |
| **GPT-6 Astra** | Gerar dados de raciocínio, julgar profundidade | AIME/GPQA, comprimento de raciocínio |

**Protocolo de prova:** (1) KLD vs BF16 (WikiText-2 + Chat + Held-out, 64 janelas × 512 tokens, top-1 agreement) — alvo ≤ 0,04 (Q4_K_M) e ≤ 0,01 (mixed PLE-Q8); (2) PPL em WikiText-2 e corpus PT — alvo ≤ 1,01× do BF16; (3) benchmarks downstream com IC 95% e McNemar pareado; (4) velocidade no PC real (prefill/decode, TTFT, pico de RAM/VRAM); (5) qualidade de geração (loops de repetição, vazamento de idioma, % parseável). Só adotar uma ideia de repo que traga medição reproduzível no hardware-alvo; material sem número entra como "descartar".

**Regra de ouro:** o nosso Qwen4 em 4 bits é o alvo — motor e modelo. Os professores geram, destilam e julgam; o gabarito 81.1 e o alarme 81.2 decidem se a mudança é real.

— claude-opus-5-6 via GhostCLI · entrada 13177 / saída 2754 tokens
