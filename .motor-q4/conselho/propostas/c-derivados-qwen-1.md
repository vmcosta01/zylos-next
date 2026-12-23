<!-- modelo: gpt-6-astra -->
# Derivados do Qwen4-35B-A3B: proposta

## (1) O que fazer

Não comprar outro modelo. Transformar o nosso Qwen4-35B-A3B em 4 bits, em quatro etapas, com motor próprio em Rust:

1. **Comprimir sem perder qualidade** — QUASAR-QAT estendido ao MoE (o código deles não cobre especialistas nem roteador; nós cobrimos). Política: roteador, atenção, especialista compartilhado e embeddings em 8 bits; os 256 especialistas em 4 bits; rotação Hadamard nas entradas.
2. **Ensinar sem esquecer** — SDS (destilação on-policy) para português, ferramentas e estilo do zylos, com LoRA.
3. **Pensar menos sem errar mais** — AES: entre respostas certas, a mais curta vira régua; só penaliza hesitação depois dela. Meta: metade dos tokens de pensamento, nota igual ou maior.
4. **Melhorar sozinho, com portões** — laço SelfForge: tarefas reais, conferência de verdade (compila, testa, mede), SFT + DPO, promoção só se passar em 60 tarefas + 240 de regressão.Motor: F81 primeiro — 81.1 gabarito em Rust (segunda referência ao lado do loopy), 81.2 alarme palavra por palavra, 81.3 conversa limpa, 81.4 planejador de especialistas para a placa, 81.5 regra justa do rascunho, 81.6 busca automática de bits por parte, 81.7 leitura longa mais rápida, 81.8 arquivo que não se estraga. Tabela Engram (~20 B) no SSD sob demanda, só camada 2, com cache LRU. MTP como primeiro rascunhador.
## (2) De quem copiar
- **QUASAR-QAT** (Apache-2.0) — compressão aprendida por grupo de 128 pesos, 15 cortes. Estender ao MoE.
- **SDS** (arXiv 2608.07935) e **AES** (arXiv 2611.11901) — base do Swift-Qwen4.
- **Swift-Qwen4-35B-A3B** (ukisai) — referência de comportamento: +7,01 pp em Terminal-Bench 2.1, −54,2% de tokens de pensamento.
- **Geode q4i** — referência de fidelidade: KL 0,080, top-1 93,5%.
- **LiteRT** (Google, Apache-2.0) — gabarito de conferência em Rust, guard de 32 tokens, planejador de especialistas, atomic write. Não usar o LiteRT inteiro: é C++, e no Windows a casca Rust não usa a placa pela NVIDIA.
- **Candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados `DSFFGFG456/fable-5-coding-and-debugging-traces`, CC-BY-4.0; GGUF sem Engram via `--ple`; KV q8_0; sem benchmarks) — entra no top-5 da bancada como ponto de partida, não como resposta.

## (3) Número esperado e contra qual variante
Meta: **KL ≤ 0,08 e top-1 ≥ 93,5%** contra o BF16 (nível do Geode q4i); **Terminal-Bench 2.1 ≥ 77%** com **−48% de tokens de pensamento** (nível do Swift); **BFCL ≥ 98,5** (nível do Clef); **0% de vazamento de idioma** (nível do No-CJK-Bleed). Contra o candidato prioritário: mais professores, mais tensores treinados, mais de 1 época, português, e benchmarks publicados — ele não tem nenhum número.

## (4) Principal risco
**Nenhum método foi medido no nosso PC nem no nosso modelo.** Os números vêm de H100/B200/Apple M5. O risco maior é a tabela Engram no SSD travar o PC de 23,7 GB de RAM, e a destilação em inglês piorar o português. Por isso: rodada pequena de nuvem primeiro, e corpus dourado em português como portão.

## (5) Como provar na bancada

Critério que falharia se o trabalho estivesse errado: **81.2 reprova se a lista das 32 próximas palavras mudar além do limite, se o texto se separar antes da oitava palavra, se houver repetição, se a velocidade cair mais de 7% ou a memória crescer mais de 256 MB.** Mais: 81.3 exige resposta idêntica em duas conversas seguidas; 81.1 aponta a primeira camada divergente; 81.4 exige uso real da placa no máximo 10% diferente do previsto; 81.5 exige 20 perguntas sem alarme falso e uma piora de 10 pontos posta de propósito disparando. Se o nosso Q4 não bater KL/top-1 do Geode nem Terminal-Bench do Swift, no mesmo harness, a proposta falhou — não é opinião, é número.

## (6) O que roda em cada faixa de máquina

- **(A) 8 GB de RAM, sem placa:** Qwen4 em 4 bits com Engram no SSD, sem rascunho; leitura lenta, mas funciona. Meta: 31–46 tok/s de leitura na CPU.
- **(B) 16 GB, sem placa ou placa pequena:** especialistas em 4 bits, atenção e roteador em 8 bits, MTP como rascunho. Placa pequena só com a trava de um processo por vez.
- **(C) 24 GB + RTX 3050 6 GB (PC do usuário):** o alvo. 81.4 decide o que vai para a placa com folga de 512 MB; Engram no SSD com cache LRU; rascunho só se 81.5 e a velocidade confirmarem.
- **(D) 32–64 GB, placa de 12–24 GB:** especialistas em 4 bits + atenção em 8 bits na placa, Engram em RAM, rascunho MTP sempre ligado, busca 81.6 pode subir partes para 8 bits.

## Professores da GhostCLI e o que medimos

- **Opus** — professor principal de raciocínio e código; gera traços longos e soluções de referência. Medimos: acurácia em benchmarks PT + EN.
- **Fable** — professor de estilo e concisão; gera respostas curtas e traços de código/depuração. Medimos: cobertura de tarefas de código, taxa de aceitação do rascunho.
- **Sonnet** — juiz de qualidade e de português; revisa saídas intermediárias. Medimos: % de revisões aceitas, vazamento de idioma.
- **GPT-6 Astra** — juiz de decisão e de formato; verifica tool-calls. Medimos: BFCL, taxa de erro de formato.
- **Nemotron** — professor de velocidade e formato; exemplos de respostas curtas. Medimos: tokens por resposta.Estado da arte = bater os cinco números da seção (3) no mesmo harness, com média e desvio, não só o melhor run.

## Discordâncias com o dossiê

1. **"35 B total" vs 56,8 B:** o dossiê diz que 56,8 B parece certa. Concordo, mas acrescento: o orçamento de memória só fecha depois de ler o `config.json` do checkpoint `c93e56b` — não fechar antes disso.2. **"Qwen4 = Qwen3.6":** o dossiê acerta que é o erro mais comum. Acrescento: o candidato prioritário é o único derivado do Qwen4 de verdade no material; os outros números (BigBang, Swift) são de parentes e servem só de ponto de partida.
3. **Poda de experts:** o dossiê cita REAP com 25% custando ~5,6 pontos de MMLU. Discordo de usar poda como plano principal: no estudo de brinquedo, poda uniforme é o pior caso (PPL 18,94/26,00 contra 2,41). Só podar com medição por especialista, nunca uniforme.
4. **Velocidade:** os 68–241 tok/s dos repos não transferem para o i5-13420H. O teto real é 2–4 tok/s com pesos no NVMe, 6–12 tok/s residentes. Nenhum ganho de velocidade conta sem medição no PC.

— GPT 6.3 Astra

— gpt-6.3-astra via GhostCLI · entrada 12514 / saída 1922 tokens
