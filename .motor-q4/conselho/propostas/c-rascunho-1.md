<!-- modelo: gpt-6-astra -->
**Rascunho — proposta para o Qwen4-35B-A3B (motor Rust, i5-13420H + RTX 3050 6 GB)**

## 1. O que fazer

Não treinar um rascunhador novo. Começar pelo que já está dentro do modelo — a cabeça MTP de 1 camada (blk.40, ~2 B de parâmetros, Q8_0 = 2,01 GB) — e só depois, se a medição no PC pedir, adicionar um segundo rascunhador pequeno treinado (EAGLE-3 / DFlash2) com os professores da GhostCLI.
Regra de decisão (81.5): o rascunho só fica ligado se a velocidade efetiva subir. Aceitação alta não basta — na CPU, 86% das palavras do rascunho foram aproveitadas e mesmo assim o modelo ficou mais lento. Medir sempre os três números juntos: taxa de aceitação, tokens por verificação e tok/s efetivo.

## 2. De quem copiar
- **MTP nativo** — `ggml-org/Qwen4-35B-A3B-GGUF` (Apache-2.0): cabeça já no checkpoint, sem treino, sem VRAM extra além de ~0,37 GiB. Padrão medido: aceitação 0,80–0,84, 1,2–1,4× em CPU.
- **EAGLE-3** — `SafeAILab/EAGLE` (MIT): árvore de tokens com features ocultas; 3,76 tokens por verificação em Qwen3-8B. Usar como segundo estágio, não como substituto.
- **DFlash2** — `z-lab/dflash` (Apache-2.0): difusão em bloco, um forward para o bloco inteiro; accept length 4,35–4,66 no Qwen4-35B-A3B (RadixArk). Candidato a drafter treinado, mas só se o PC provar ganho.
- **n-gram** — `MNN ngram.hpp` (Apache-2.0): fallback sem modelo, aceitação 26–36% em prosa; útil quando a cabeça MTP desliga.

## 3. Números esperados e contra quem
Meta no PC real (não em B200/H200): **≥1,4× sobre o baseline sem rascunho** em prosa e código, aceitação ≥0,80 em prosa e ≥0,85 em código. Referência a bater: o candidato `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0, LoRA rank 32, 1 época, roteadores congelados, sem benchmarks no cartão) — nosso plano publica os números que ele não tem.

## 4. Principal risco

A cabeça MTP é de 1 camada e o ganho em CPU é modesto (1,2–1,4×). Se a 3050 ficar instável (tela azul já vista), o rascunho em GPU pode custar mais que o ganho. Por isso 81.4 (planejador de VRAM, folga de 512 MB) e 81.5 (regra justa) vêm antes de qualquer otimização agressiva.

## 5. Como provar na bancada

- **81.1** — gabarito Rust lento do Qwen4 (LiteRT `trtllm/*_reference.h`, Apache-2.0): cada camada deve bater dentro de erro pré-definido; erro proposital deve ser apontado na camada certa.
- **81.2** — alarme palavra por palavra: reprova se a lista top-32 mudar além do limite, se o texto se separar antes da 8ª palavra, se entrar em repetição, se a velocidade cair >7% ou a memória crescer >256 MB.
- **81.3** — conversa limpa: mesma pergunta, duas conversas seguidas, sem fechar o programa; a resposta deve ser idêntica.
- **81.5** — 20 medições, queda >5 pontos ou >desvio padrão; velocidade decide ligar/desligar.

## 6. Faixas de máquina

- **(A) 8 GB sem placa:** MTP em CPU, n-max 2, tabela Engram no SSD sob demanda. Meta: 1,2–1,4×.
- **(B) 16 GB sem placa ou placa pequena:** MTP + n-gram fallback; 81.6 busca bits por parte (4 bits nos especialistas, 8 bits no roteador/attention).
- **(C) 24 GB + RTX 3050 6 GB (PC do usuário):** 81.4 coloca só os especialistas quentes na placa, resto na RAM; MTP + DFlash2 como segundo estágio se 81.5 aprovar.- **(D) 32–64 GB, placa 12–24 GB:** DFlash2/EAGLE-3 completos, batch maior, 81.7 (agrupar por especialista) para leitura longa.

## Papéis dos professores (GhostCLI)

- **Opus 5.6** — juiz principal: qualidade de saída, português, regressão; decide promoção de versão.
- **Fable 5.2** — gerador de dados: prompts, traços de código, casos de teste; revisa qualidade dos dados.
- **Sonnet 5.5** — revisora: código, consistência, regressões.
- **GPT-6.3 Astra** — segundo juiz: código, matemática, agente.
**Estado da arte — como provar:** velocidade ≥1,4× no PC real, aceitação ≥0,80/0,85, GPQA ≥81,8% (padrão QUASAR Q4_K_M), GSM8K/MATH-500 accept length ≥4,5, corpus dourado em português como portão, 60 tarefas + 240 de regressão (padrão SelfForge). Números de GPU de datacenter são ponto de partida, não promessa.

— gpt-6.3-astra via GhostCLI · entrada 10070 / saída 1319 tokens
