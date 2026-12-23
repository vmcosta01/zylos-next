<!-- modelo: gpt-6-astra -->
# Avaliação — como medir o nosso Qwen4-35B-A3B em 4 bits

## (1) O que fazer

A avaliação não é um teste final: é o **motor de decisão** do projeto. Cada mudança (quantização, destilação, rascunho, placa) só entra se passar num portão medido no PC real. O plano tem 5 camadas:

1. **Gabarito primeiro (81.1).** Antes de medir qualidade, provar que a conta está certa: versão lenta em Rust do Qwen4 (referência do LiteRT, Apache-2.0, `litert/vendors/nvidia/trtllm/*_reference.h`, `ple_tail.h`) ao lado do `loopy`. Se o motor erra a camada 2, todo KLD depois é mentira.
2. **Alarme por palavra (81.2) + conversa limpa (81.3).** Comparar as 32 próximas palavras mais prováveis antes/depois de cada mudança; reprovar se a lista muda além do limite, se o texto se separa antes da 8ª palavra, se entra em repetição, se a velocidade cai >7% ou a memória cresce >256 MB. E exigir a mesma resposta em duas conversas seguidas sem fechar o programa.
3. **Qualidade de quantização.** KLD e top-1 contra o BF16, em WikiText-2, chat e held-out (64 janelas × 512 tokens, logits fp32 — protocolo do `lookatmyquant`). Alvo: KLD ≤ 0,04 (nível Q4_K_M) e ≤ 0,01 (nível PLE-Q8). Piso de ruído: BF16 contra si mesmo dá KLD 0,0149 e top-1 95,20% — abaixo disso, "melhor" é ilusão.
4. **Qualidade de destilação.** Benchmarks downstream com IC 95% e McNemar pareado: GSM8K, MMLU, HumanEval, BFCL, GPQA-Diamond, AIME, Terminal-Bench. Meta: igualar ou passar o BF16 em 4 bits, sem queda em português (corpus dourado 68.1 como portão).
5. **Velocidade no PC real.** tok/s de prefill e decode, TTFT, pico de RAM/VRAM, processo fresco, estado térmico controlado. Ganho só conta se a medição no PC confirmar — números de desktop (3090: 380,6 tok/s; 4090: 446,8; 5090: 495,7) são ponto de partida, não promessa.
**Professores GhostCLI (cada um com papel e métrica):**
- **Opus 5.5** — gerar dados de decisão/roteamento e revisar traces. Prova: AUROC/recall no corte (CLINC150+OOS, JBB).
- **Fable 5.2** — gerar traces de código e julgar qualidade. Prova: HumanEval+, BFCL, KLD vs BF16.
- **Sonnet 5.5** — gerar dados de português e julgar fluência. Prova: PPL em PT, taxa de vazamento de idioma.
- **GPT-6 Astra** — professor de raciocínio longo. Prova: AIME/GPQA, comprimento de raciocínio.

**Candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados CC-BY-4.0; sem Engram, via `--ple`; KV q8_0; **sem benchmarks**) entra no top-5 como referência de destilação, não de KLD. Fazemos melhor com: traces próprios via GhostCLI (vários professores), eixo de português, mais tensores treinados (não só atenção + GDN + compartilhado) e avaliação publicada.

**F81 reforça:** 81.1 gabarito Rust (2ª referência ao lado do `loopy`); 81.4 planejador de placa (reforça 68.5 e 68.10); 81.5 regra justa do rascunho (reforça 68.8); 81.6 busca automática de bits por parte (reforça 68.3); 81.8 arquivo que não se estraga (reforça 68.4). 81.2, 81.3 e 81.7 também fazem parte.
## (2) De quem copiar

- **LiteRT (Google, Apache-2.0)** — gabarito de referência, alarme por palavra, planejador de especialistas, regra de aceitação, busca de bits, leitura agrupada, gravação atômica. Não colocar o LiteRT dentro do zylos (é C++; a casca Rust não usa a RTX pelo caminho NVIDIA no Windows).- **QUASAR-QAT (Apache-2.0)** — QAT com destilação e escolha de corte por grupo de 128 pesos. Estender ao MoE (roteador e especialistas não estão no código deles).
- **SDS (arXiv 2608.07935)** — destilação on-policy: mantém 93% da nota em matemática difícil (treino comum: 53%).- **AES (arXiv 2611.11901)** — compressão de raciocínio: 47% menos tokens, nota igual ou maior (7B: 74,1% → 75,2%).
- **SelfForge** — laço de auto-melhoria com portões (60 tarefas + 240 de regressão; Gen-3.2: 189/240 vs 174/240).
- **DFlash (arXiv 2602.06036)** — rascunho em bloco: 3,61× no MATH500 (1116,3 tok/s, B200).
- **Yanyun233 Q4-Mixed (PLE-Q8)** — teto de qualidade: KLD 0,00746–0,01177, top-1 até 98,61%, BFCL 92,00%, HumanEval+ 89,02%.

## (3) Número esperado e contra qual variante
- **KLD ≤ 0,04** contra o BF16 (bater o QUASAR-QAT Q4_K_M: 0,0345–0,0554; Swift Q4_K_M: 0,0312–0,0530) e **≤ 0,01** no modo misto PLE-Q8 (bater Yanyun233: 0,00746–0,01177).- **PPL ≤ 1,01× do BF16** no mesmo corpus (WikiText-2 e PT).
- **Benchmarks ≥ BF16** em GSM8K/MMLU/HumanEval/BFCL/GPQA/AIME, com IC 95% e McNemar — e acima do candidato Fable-5 (que não tem números, então publicamos os nossos).
- **Velocidade:** ≥ 15% mais rápida na leitura de 8 mil palavras (81.7) e rascunho só ligado se a queda passar de 5 pontos ou da variação normal (81.5) — medido no i5-13420H + RTX 3050 6 GB, não no Google.

## (4) Principal risco
**O PC não tem RAM para o modelo inteiro.** 56,8 B × ~4 bits ≈ 28 GB > 23,7 GB de RAM, mais a tabela Engram (~20,5 B, ~10 GB a 4 bits, só camada 2). Se o streaming do NVMe e o cache de linhas quentes falharem, o sistema trava por paging/thrashing — e a RTX 3050 já deu tela azul. Por isso 81.4 (planejador com folga de 512 MB) e 81.8 (gravação atômica) vêm antes de qualquer promessa de velocidade.

## (5) Como provar na bancada

Critério que falharia se o trabalho estivesse errado: **o gabarito Rust (81.1) e o motor rápido rodam a mesma entrada; o teste aponta a primeira camada divergente.** Se a quantização errasse, o KLD cairia acima de 0,04 e o alarme 81.2 reprovaria. Se a destilação esquecesse, o GSM8K cairia abaixo de 93% da nota do BF16. Se o rascunho atrapalhasse, a velocidade cairia >7% e o 81.5 desligaria. Se a placa estourasse, o uso real desviaria >10% do previsto (81.4). Se o arquivo se estragasse, a conferência rápida de 4 KB falharia (81.8). **Sem medição no PC, não há ganho — só hipótese.**
## (6) Faixas de máquina

- **(A) 8 GB de RAM, sem placa:** só o núcleo MoE em 4 bits, Engram no SSD sob demanda, sem rascunho, sem placa. Meta: rodar sem travar; velocidade modesta.
- **(B) 16 GB sem placa ou placa pequena:** núcleo + cache de especialistas quentes em RAM; placa só para atenção/atenção esparsa. Meta: prefill aceitável, decode limitado pela CPU AVX2.
- **(C) 24 GB + RTX 3050 6 GB (PC do usuário):** o alvo. Planejador 81.4 decide o que vai para a placa (folga 512 MB, trava de um processo por vez), Engram no SSD, rascunho MTP/DFlash só se 81.5 aprovar. Meta: ≥ 15% de ganho de leitura, sem tela azul, sem paging.
- **(D) 32–64 GB, placa 12–24 GB:** especialistas quentes na placa, Engram em RAM, rascunho em bloco (DFlash) e busca de bits 81.6 com mais liberdade. Meta: velocidade próxima do teto de desktop, qualidade igual ao BF16.

## Discordâncias com o dossie

1. **"Melhor que todas as variantes" é promessa, não medição.** Nenhum cartão traz KLD/PPL/benchmark completo medido no hardware do usuário. O dossie acerta ao tratar isso como hipótese — mas eu iria além: o piso de ruído (BF16 vs BF16: KLD 0,0149) invalida qualquer "melhor" com diferença menor que isso.
2. **Velocidade do MTP: 83% (QUASAR) vs 0,42–0,50 (hoodllm).** Ambos certos: o primeiro é aceitação de token, o segundo é fração de passos. Não confundir — e no PC do usuário, 86% de aceitação ainda deixou o modelo mais lento (81.5). Decisão por velocidade, não por aceitação.
3. **PPL do modelo base: 4,11 vs 7,50 vs 7,25.** Corpora diferentes (WikiText-2 vs outro). Sempre reportar o corpus junto; sem isso, o número não vale nada.
4. **"TurboQuant 3,5 bits sem perda"** — alegado, sem KLD/PPL. Hipótese até validar no nosso harness.
5. **Downloads ≠ qualidade:** mradermacher tem 117.407 downloads e nenhum número. Popularidade não é medição.

**Regra de ouro:** só adotar uma ideia de repo que traga medição reproduzível no hardware-alvo. Material sem número entra como "descartar".

— gpt-6.3-astra via GhostCLI · entrada 13142 / saída 2551 tokens
