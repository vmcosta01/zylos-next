<!-- modelo: claude-sonnet-5-5 -->
# Derivados do Qwen4-35B-A3B: o nosso, em 4 bits, com motor próprio

## 1. O que fazer

O alvo não é "o que cabe no PC" — é transformar o **nosso Qwen4-35B-A3B em 4 bits**, com motor em Rust, usando os modelos da GhostCLI como professores e juízes. Em quatro etapas, nesta ordem:

1. **Comprimir sem perder qualidade** — destilação do BF16 para o 4 bits, com escolha de "corte" por grupo de 128 pesos e peso maior para os números mais sensíveis. Roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits (ou menos). Rotação Hadamard nas entradas antes de comprimir.
2. **Ensinar sem esquecer** — destilação on-policy: o professor vê a resposta certa, o aluno gera sozinho e aprende com o próprio texto, com um freio que puxa de volta quando erra cedo. É o jeito de ensinar português, ferramentas e estilo do zylos sem quebrar o resto.
3. **Pensar menos sem errar mais** — entre várias respostas certas, a mais curta vira a régua; nas mais longas, só as palavras de hesitação depois da régua são desestimuladas. Respostas erradas não são punidas por tamanho.
4. **Melhorar sozinho, com portões** — o modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino, e um novo peso só é promovido se passar em 60 tarefas + 240 de regressão.

O motor precisa de: tabela de n-gramas (PLE/engram, só camada 2) lida do SSD sob demanda com cache; estado das 30 camadas recorrentes salvo e restaurável; atenção esparsa com indexador (orçamento de 2.048 tokens) nas 10 camadas de atenção; precisão mista por tensor; adaptadores LoRA ligáveis por passada; e a cabeça MTP já presente como primeiro rascunhador.
## 2. De quem copiar

| De onde | O quê | Licença |
|---|---|---|
| **QUASAR-QAT** (artigo 2608.13966) | Quantização aprendida por tensor, destilação do BF16 | Apache-2.0 |
| **SDS** (artigo 2608.07935) | Destilação on-policy contextual, base do Swift | — |
| **AES** (artigo 2611.11901) | Controle de comprimento do raciocínio | — |
| **Swift-Qwen4-35B-A3B** (ukisai) | Destilação on-policy + entropy-sparing; +7,01 pp em Terminal-Bench 2.1, −54,2% de tokens de pensamento | — |
| **SelfForge** | Laço de tarefas reais + portões de promoção | — |
| **Geode q4i** | Fidelidade de quantização: KL 0,080 / top-1 93,5% | — |
| **LiteRT** (google-ai-edge/litert, bb5f52c3) | Gabarito de referência em Rust, alarmes, planejador de placa, busca de bits | Apache 2.0 |
| **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF** | Candidato prioritário: LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados `DSFFGFG456/fable-5-coding-and-debugging-traces` | Apache-2.0; dados CC-BY-4.0 |

## 3. Número esperado e contra quem

Contra o **Swift-Qwen4-35B-A3B** (o melhor medido em qualidade por token) e contra o **Geode q4i** (o melhor medido em fidelidade). Metas: KL ≤ 0,08 e top-1 ≥ 93,5% (nível do Geode); Terminal-Bench 2.1 ≥ 77,1% e tokens de pensamento −48% vs base (nível do Swift); GSM8K ≥ 87,87 / MMLU ≥ 83,73 (nível do Qwen3.6-35B-A3B, parente mais medido); BFCL ≥ 98,5 (nível do Clef). **Contra o candidato prioritário:** mais dados (nossos próprios traços via GhostCLI, não só o dataset do Fable-5), vários professores, português, mais tensores treinados e avaliação publicada — o candidato não tem benchmarks no cartão.

## 4. Principal risco

**Nenhum método foi publicado num MoE de 35B, exceto o Swift (sem receita completa) e o SelfForge (sem custo).** O QUASAR só cobre atenção e MLP densos — especialistas e roteador do MoE não estão no código deles. E os custos de nuvem (8 GPUs H100, ~1 bilhão de tokens, 12–36 h, US$ 150–400) são estimativas, não medições. Se a destilação for só em inglês, o português piora sem quebrar o resto — por isso o corpus dourado em português entra como portão.

## 5. Como provar na bancada

Critério que falharia se o trabalho estivesse errado: **81.2 — alarme palavra por palavra.** A cada mudança, comparar a lista das 32 próximas palavras mais prováveis antes e depois. Reprova quando a lista muda além do limite, quando o texto se separa antes da oitava palavra, quando entra em repetição, quando a velocidade cai mais de 7% ou a memória cresce mais de 256 MB. Se o motor ou a quantização estiverem errados, o 81.2 reprova antes de qualquer benchmark bonito. Complemento: **81.1** (gabarito em Rust aponta a primeira camada divergente), **81.3** (mesma pergunta, duas conversas seguidas, mesma resposta — reprova se sobrar estado), **81.4** (uso real da placa no máximo 10% diferente do previsto), **81.5** (rascunho só desliga se a queda passar de 5 pontos ou da variação normal), **81.6** (receita adaptativa muda menos as respostas que o 4 bits por igual, com arquivo no máximo 10% maior), **81.8** (interromper a gravação em vários pontos sempre deixa um arquivo inteiro).
## 6. O que roda em cada faixa de máquina

- **(A) 8 GB de RAM, sem placa:** só o corpo MoE em 4 bits, sem a tabela Engram (fica no SSD, sob demanda); especialistas em 4 bits, roteador/atenção em 8 bits. Velocidade baixa, mas roda.
- **(B) 16 GB, sem placa ou placa pequena:** corpo + Engram em cache parcial; planejador 81.4 decide o que vai para a placa, com folga de 512 MB. Rascunho MTP ligado só se a medição mostrar ganho (81.5).- **(C) 24 GB + RTX 3050 6 GB (o PC do usuário):** o alvo completo — 81.4 coloca os especialistas quentes na placa e os frios na RAM; Engram no SSD com cache LRU; trava de um processo por vez na placa (tela azul); 81.7 agrupa palavras por especialista para acelerar a leitura longa.
- **(D) 32–64 GB, placa de 12–24 GB:** tudo residente, sem troca de especialistas; 81.6 pode subir partes frágeis para 8 bits sem apertar o orçamento; treino de LoRA local viável.

## Como cada professor entra
| Professor | Papel | O que gera |
|---|---|---|| **Opus** (Claude Opus 5.6) | Professor principal de raciocínio e código | Traços de raciocínio longos, soluções de referência, testes de código |
| **Fable** (Claude Fable 5.2) | Professor de estilo e concisão | Respostas curtas, exemplos de "pensar menos" |
| **Sonnet** (Claude Sonnet 5.5) | Juiz de qualidade e de português | Pontuação de respostas, detecção de vazamento de idioma |
| **GPT-6 Astra** | Juiz de decisão e de formato | Verificação de tool-calls, formato de saída |
| **Nemotron** (NVIDIA) | Professor de velocidade e de formato | Exemplos de respostas curtas, dados de eficiência |

**O que medimos para provar estado da arte:** fidelidade (KL ≤ 0,08, top-1 ≥ 93,5%), qualidade (GSM8K, MMLU-Pro, Terminal-Bench 2.1, DeepSWE v1.1), eficiência (tokens de pensamento −48% vs base, tempo até a primeira palavra no PC real), português (IFEval em português, 0% de caracteres CJK/Han) e decisão (BFCL ≥ 98,5, ToolRet, API-Bank). Média e desvio, não só o melhor run.
## Discordo do dossiê em dois pontos

1. **"35 B total" vs 56,8 B:** o dossiê diz que a segunda parece certa porque a tabela Engram tem ~20 B. Concordo com a conclusão, mas o motivo é mais forte: o `config.json` do checkpoint `c93e56b` é a única fonte que fecha o orçamento — README e cartão podem contar só o corpo MoE. Sem ler o `config.json`, qualquer número de memória é palpite.2. **"Nenhum derivado é do Qwen4"**: o dossiê trata o Swift como "o mais próximo", mas o Swift é derivado do Qwen3.6-35B-A3B, não do Qwen4. Isso importa: o ganho de +7,01 pp em Terminal-Bench é de um parente, não do nosso modelo. O candidato prioritário é o único derivado do próprio Qwen4-35B-A3B — e é por isso que ele entra no top-5 mesmo sem benchmarks.

**Resumo:** o melhor derivado publicado hoje é o Swift-Qwen4-35B-A3B por qualidade por token, e o Geode q4i por fidelidade. Mas nenhum é o nosso Qwen4-35B-A3B em 4 bits com motor próprio. O plano é: (1) gabarito em Rust (81.1), (2) alarmes (81.2, 81.3), (3) planejador de memória (81.4, 81.8), (4) rascunho e compressão adaptativa (81.5, 81.6, 81.7), e (5) destilação com professores da GhostCLI medindo KL, top-1, GSM8K, MMLU-Pro, Terminal-Bench e português.

— claude-sonnet-5-5 via GhostCLI · entrada 12546 / saída 2433 tokens
