<!-- modelo: gpt-6-astra -->
# zylos-ensina — proposta

## 1. O que fazer

Transformar o nosso Qwen4-35B-A3B em 4 bits, motor e modelo, em quatro etapas, nesta ordem:

1. **Comprimir (QUASAR estendido ao MoE):** o modelo em 16 bits é o professor; a cópia em 4 bits imita as respostas dele. Por grupo de 128 pesos, escolher o melhor "corte" entre 15 opções,pesando os números mais sensíveis. Roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits (ou menos). Opcional: rotação Hadamard nas entradas.
2. **Ensinar sem esquecer (SDS):** o professor é o próprio modelo vendo a resposta certa; o aluno é o mesmo modelo sem ver a resposta, gerando sozinho. Aprende com o que ele mesmo escreveu, com um "freio" que puxa de volta quando ele erra cedo. Feito com LoRA.
3. **Pensar menos sem errar mais (AES):** treino por reforço; entre várias respostas certas, a mais curta vira a régua; nas mais longas, só as palavras de hesitação depois da régua são desestimuladas. Respostas erradas não são punidas por tamanho.
4. **Melhorar sozinho, com portões (SelfForge):** o modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão).
O motor em Rust precisa de: tabela de n-gramas lida do SSD sob demanda (só camada 2), com cache das linhas mais usadas; estado das 30 camadas recorrentes salvo e restaurável; atenção esparsa com indexador (orçamento de 2.048 tokens) nas 10 camadas de atenção; precisão mista por tensor; ligar e desligar adaptadores LoRA por passada (SoloSpec); e a cabeça MTP que já vem no modelo como primeiro rascunhador.

## 2. De quem copiar

- **QUASAR-QAT** (Apache-2.0) — compressão por grupo de 128 pesos, 15 cortes, pesos sensíveis. O código deles só cobre atenção e MLP densos; especialistas e roteador do MoE não estão cobertos — é o que estendemos.- **SDS** (artigo 2608.07935) — destilação on-policy com freio, LoRA.
- **AES** (artigo 2611.11901) — eficiência adaptativa, régua da resposta mais curta.
- **Swift-Qwen4** — combinação SDS + AES no Qwen4; Terminal-Bench 70,1% → ~77,1% com 48% menos tokens. Não publica a receita completa.
- **SelfForge** (DeepSeek, MIT) — laço de auto-melhoria com portões; Gen-3.2: 189/240 contra 174/240 do original, zero regressões.
- **LiteRT do Google** (Apache 2.0, `bb5f52c3`) — não entra como motor (é C++; a versão Rust não usa a placa NVIDIA no Windows). Serve como gabarito: 81.1 é uma versão lenta em Rust das contas do Qwen4, com teste que aponta a primeira camada divergente.
- **Candidato prioritário:** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces`, CC-BY-4.0; GGUF sem a tabela Engram, que vai à parte via `--ple`; KV q8_0; **sem benchmarks no cartão**).

## 3. Número esperado e contra qual variante publicada

O candidato prioritário não tem benchmark no cartão, então "melhor que ele" é uma promessa até a bancada medir. O alvo é: **vencer o Fable-5-Coding-Distilled no nosso PC** — mais tensores treinados (não só atenção + GatedDeltaNet + especialista compartilhado, mas também roteadores e especialistas), vários professores, português, e avaliação publicada. O número de referência do QUASAR em 4 bits é pequeno (Qwen3-4B: 41,0 vs 41,1 pontos); em 2–3 bits é grande. No Gemma-4 pequeno em GGUF 4 bits: metade do erro do QAT oficial do Google. Na ficha do Qwen4: o Q4_K_M deles empata com o original no GPQA (81,8%).

## 4. Principal risco

**Nenhum método foi publicado num MoE de 35B com a receita completa.** O QUASAR só cobre atenção e MLP densos; o Swift-Qwen4 não publica a receita completa; o SelfForge não publica custos. Os custos de nuvem são estimativas (8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12–36 h, US$ 150–400) — palpite do modelo, não do artigo. E a destilação pode piorar o português se os dados forem só em inglês: o corpus dourado em português (68.1) entra como portão.

## 5. Como provar na bancada (criterio que falharia se o trabalho estivesse errado)

- **81.1:** cada peça bate com o gabarito dentro de erro máximo definido antes de programar (o Google usa 0,001); um erro posto de propósito é apontado na camada certa.
- **81.2:** a lista de 32 próximas palavras não muda além do limite; texto não se separa antes da 8ª palavra; sem repetição; velocidade cai ≤7%; memória cresce ≤256 MB.
- **81.3:** mesma pergunta, duas conversas seguidas, sem fechar o programa, mesma resposta.
- **81.4:** nenhum plano simulado invade a folga de 512 MB; uso real no PC ≤10% diferente do previsto.
- **81.5:** só reprova se a queda passar de 5 pontos ou da variação normal (medida no nosso modelo).
- **81.6:** a receita muda menos as respostas que a de 4 bits por igual, medida pelo 81.2, com arquivo no máximo 10% maior.
- **81.7:** leitura de 8 mil palavras ≥15% mais rápida no PC, com as mesmas respostas.
- **81.8:** interromper a gravação em vários pontos sempre deixa um arquivo inteiro e utilizável.

## 6. O que roda em cada faixa de máquina
- **(A) 8 GB de RAM sem placa:** só o motor de decisão e o rascunho rápido; o Qwen4 não cabe — o pack UD-Q4_K_M pesa 35,2 GB contra ~29,7 GB somando RAM+VRAM. Roda o modelo de decisão e o decompilador.
- **(B) 16 GB sem placa ou placa pequena:** Qwen4 em 4 bits com streaming de experts do SSD, devagar; a tabela Engram fica no SSD com cache de linhas quentes. Sem placa, sem trava de um processo.
- **(C) 24 GB + placa de 6 GB (o PC do usuário):** trunk em GPU + tabela Engram em RAM/SSD + experts em RAM; a placa só por uma trava, um processo por vez (a placa já causou tela azul). O teto de 7,5 GB "to prevent OS crashes" no harness Windows 11 com RTX 8 GB é o dado mais próximo de uma medição local.
- **(D) máquinas maiores (32–64 GB, placa de 12–24 GB):** o Qwen4 em 4 bits inteiro em RAM+VRAM, sem streaming; a busca automática de bits (81.6) pode devolver 8 bits às partes frágeis sem custo de latência.

## Discordâncias com o dossiê

1. **"O Qwen4 cabe no PC" vs "o Qwen4 não cabe no PC".** O material de referência diz que o pack de 35B em 4 bits cabe em 23,7 GB de RAM via CPU/offload, devagar. Mas o orçamento real é 35,2 GB (UD-Q4_K_M) contra ~29,7 GB somando RAM+VRAM. **Parece certa a segunda:** o SSD é obrigatório, e o "cabe" só vale com streaming de experts por NVMe→PCIe.
2. **"MTP rende" vs "MTP não rende".** Um relatório diz que MTP não rende no llama.cpp; outro diz que o bloco MTP do Qwen4 tem 83% de aceitação, 3,46 tokens por passo. **Parece certa a segunda para o nosso caso:** a cabeça MTP já vem no modelo, e o ganho depende de usar 2 draft tokens com cabeça MTP embutida, não de um drafter separado.
3. **"KV q8_0 é suficiente" vs "KV q4 viável".** O candidato prioritário usa KV q8_0; o material de referência diz que q4 viável exige Hadamard/QAQ antes de quantizar K e V, e separar K e V em tipos distintos. **Parece certa a segunda para o nosso motor:** q4 sem rotação quebra; q8_0 é o seguro, q4 é o alvo com rotação.
4. **"O zylos já tem constituição" vs "o zylos não tem constituição".** O PLANO-100 tem 22 conceitos canônicos, 10 camadas, 15 documentos obrigatórios por projeto. Mas nenhum dos 4 pacotes de referência traz regras constitucionais, trajetórias/falhas reais ou dados de comportamento do zylos. **Parece certa a segunda para o que o modelo precisa aprender:** a constituição existe no papel, mas não está em dados de treino.

## Como cada professor entra (GhostCLI)

- **Opus 5.5:** gerar dados (traços de código/depuração) + julgar (juiz por evidência com `ground` obrigatório e refutação válida).
- **Fable 5.2:** revisar (revisão de PRs) + destilar (estilo) + juiz de segunda opinião (`zylos-panel`).
- **Sonnet 5.5:** gerar dados (traços de agente) + revisar (spec) + juiz de qualidade.
- **GPT-6 Astra:** julgar (juiz por evidência) + revisar (plano) + juiz de custo/qualidade.

Regras que os professores herdam: prova por artefato (handoff é artefato salvo em disco com 5 seções; `proof.mjs` prova cobertura de estados; `verificar-gate.mjs` bloqueia declarar "pronto" com stubs/TODOs abertos); nada simulado (mocks determinísticos servem só para desenvolver; os números de GPU do inferouter/vLLM são mock e não podem virar conclusão); revisão por outro modelo (juiz ≠ gerador, com agente-auditar isolado obrigatório); juiz por evidência; mordida (reverter a correção e exigir teste vermelho antes de aceitar o verde); sigilo (chave de auditoria gerada na primeira subida e guardada no `zylos-vault` AES-GCM; falha atual medida = assinatura com a chave literal `b"placeholder"` em `orchestrator.rs:158`).

## O que medimos para provar que chegamos ao estado da arte

- **Prova por artefato:** cada afirmação de ganho vem com artefato reproduzível no hardware-alvo (tokens/s com 6 GB de VRAM, pico de RAM, PPL/KLD).
- **Comparação pareada com IC:** vitória só declarada com holdout e braço de comparação pareado.
- **Juiz por evidência:** `proof.mjs` prova cobertura de estados do `APP_FLOW.md`; `verificar-gate` barra fase sem gate verde.
- **Mordida:** reverter a correção e exigir teste vermelho antes de aceitar o verde.
- **Sigilo:** chave de auditoria gerada na primeira subida e guardada no `zylos-vault` (AES-GCM).

## O que ainda não se sabe

- Nenhum número de velocidade foi medido no PC do usuário. Os 5–6 tok/s em streaming puro de flash e 8,76 tok/s com 1,8 GB/tok de RAM são de outro hardware. O teto de ~3–6 tok/s se os pesos vierem só do NVMe é derivado, não medido.
- Nenhum benchmark do candidato prioritário. O cartão do `banyohavlusu23` não traz benchmarks.
- Nenhum dado sobre o comportamento do Qwen4 em português. O corpus de treino do candidato é CC-BY-4.0 em inglês.
- Nenhuma medição de 81.1–81.8 no PC. Os itens são propostas com dias estimados, não medições.
- Nenhuma prova de que a tabela Engram de ~20,5B parâmetros cabe em SSD com cache de 4 MiB sem travar. O padrão existe, mas o ganho no nosso PC é desconhecido.

## Ordem sugerida

1. 81.1 primeiro (os outros dependem do cálculo estar certo).
2. 81.2 e 81.3 como alarmes.
3. 81.4 e 81.8 junto com a construção do motor (68.4 e 68.5).
4. 81.7, 81.5 e 81.6, cada um só continua se a medição mostrar ganho.

Ganho de velocidade só conta se a medição no PC confirmar; números do Google são ponto de partida, não promessa.

— gpt-6.3-astra via GhostCLI · entrada 17315 / saída 3063 tokens
