<!-- modelo: gpt-6-astra -->
# Professor por parte — o nosso Qwen4-35B-A3B em 4 bits

## 1. O que fazer

**Não é comprar um modelo pronto. É transformar o nosso.** O motor em Rust (F68) é o juiz de tudo: primeiro ele aprende a contar certo (81.1), depois aprende a não piorar (81.2/81.3), depois aprende a caber na placa (81.4/81.8), e só então recebe os professores.
A ordem é a do documento de 19/12, com um ajuste: **o roteador vai primeiro, não por último.** O roteador é barato em tempo e caro em memória — 256 experts por camada, top-8 + 1 compartilhado. Se ele errar, tudo o resto treina sobre areia. Por isso a Etapa A (QUASAR estendido ao MoE) começa pelo roteador, não pela atenção.

**O que muda no comportamento:** cada professor ensina uma parte, e cada parte tem seu próprio teste. Programação, agente, português, raciocínio, factualidade, decisão, resumo, rascunho. Nenhum professor ensina tudo — é o título do tema.
## 2. De quem copiar

| Fonte | O que copiar | Licença ||---|---|---|
| `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` | LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, KV q8_0, `--ple` | Apache-2.0 |
| `greghavens/kimi-k3-coding-and-debugging-traces` | Trajetórias de código; queda de loss 0,8353 → 0,4218 em 50 steps | Apache-2.0 |
| `ukisai/Swift-Qwen4-35B-A3B` | Terminal-Bench 70,11% → 77,12%, LiveCodeBench +7,1 pp, −48,2% de tokens | Apache-2.0, gated |
| `H2S` (arXiv 2609.31382) | 4K de saída mantém 97,1% do desempenho de 16K; 6.647 exemplos | — |
| `google-ai-edge/litert` (bb5f52c3) | Gabarito de referência, guard de aceitação, planejador de experts, busca de bits | Apache 2.0 |
**Não copiar:** o LiteRT inteiro (C++, não Rust, não usa a RTX 3050 pelo caminho NVIDIA). Só as ideias, como o relatório de 23/12 diz.

## 3. Números esperados e contra quem

**Contra o candidato prioritário** (banyohavlusu23): ele tem **zero benchmarks no cartão**. Nosso alvo: bater os números dele em HumanEval+/MBPP+/LiveCodeBench com IC95, e publicar. Se não publicarmos, não vencemos — é o ponto do 81.2.**Contra o Swift-Qwen4:** Terminal-Bench 77,12% e −48,2% de tokens. Nosso alvo: igual ou melhor, com a tabela Engram presente (ele não tem) e com o roteador medido.
**Contra o QUASAR:** em 4 bits a vantagem sobre métodos comuns é pequena (41,0 vs 41,1); em 2–3 bits é grande. Então não prometemos milagre em 4 bits — prometemos **KLD ≤ 0,05** e **GPQA 81,8%** (o número do Q4_K_M deles) no nosso motor.**Velocidade:** nenhum número publicado transfere para o i5-13420H/RTX 3050. Piso: 8 GB de VRAM nos benchmarks deles. Nosso alvo: medir no PC, com 81.7 (agrupar por expert) e 81.5 (regra justa do rascunho). Se a medição não mostrar ganho, o item é descartado — regra do 81.7.

## 4. Principal risco

**O roteador.** O QUASAR não cobre MoE. Se a busca de bits (81.6) começar com tudo em 4 bits e devolver 8 bits só aos frágeis, mas o roteador for medido errado, o modelo inteiro degrada sem alarme. Por isso: roteador em 8 bits, experts quentes em 8 bits, frios em 4 bits — e o 81.2 reprova se a lista de 32 próximas palavras mudar além do limite.

Segundo risco: **a tabela Engram de ~20,5 B** (~10 GB a 4 bits) só na camada 2. Se o cache de linhas quentes falhar, o PC trava. Por isso 81.4: folga de 512 MB, custo de trazer do NVMe, e a placa só recebe o que couber.

## 5. Como provar na bancada

Critério que falharia se o trabalho estivesse errado:

1. **81.1** — gabarito Rust do Qwen4 (miniatura com números sorteados) aponta a primeira camada divergente. Se o motor e o gabarito divergirem, o erro é de conta, não de texto.
2. **81.2** — alarme: reprova se a lista de 32 próximas palavras mudar além do limite, se o texto se separar antes da oitava palavra, se entrar em repetição, se a velocidade cair >7% ou a memória crescer >256 MB.
3. **81.3** — mesma pergunta, duas conversas seguidas, sem fechar o programa: a resposta tem que ser idêntica. Se não for, sobrou estado da conversa anterior.
4. **81.5** — rascunho só é declarado pior se a queda passar de 5 pontos ou da variação normal. Na CPU, 86% de aceitação ainda deixou o modelo mais lento — a velocidade decide.
5. **81.8** — interromper a gravação em vários pontos, inclusive na troca: o arquivo tem que ficar inteiro e utilizável.

**Critério final:** Qwen4-35B-A3B em 4 bits, rodando no PC alvo, bate GPQA 86,6, AIME 90,83, Terminal-Bench 77,12%, com KLD ≤ 0,05 e velocidade medida no i5-13420H/RTX 3050 — não em GPU de nuvem.

## 6. O que roda em cada faixa de máquina
| Faixa | Motor | Modelo |
|---|---|---|
| **A — 8 GB RAM, sem placa** | CPU AVX2, tudo em RAM, Engram no SSD sob demanda | Qwen3.5-4B ou Qwen4 com só a camada 2 em SSD; sem MTP |
| **B — 16 GB, sem placa ou placa pequena** | CPU + cache de experts quentes; 81.4 com folga de 512 MB | Qwen4-35B-A3B 4 bits, roteador 8 bits, experts frios 4 bits |
| **C — 24 GB + RTX 3050 6 GB (o PC do usuário)** | F68 completo: 81.1–81.8, SoloSpec, MTP, planejador de placa | Qwen4-35B-A3B 4 bits, ~10 GB de Engram no SSD, experts quentes na placa |
| **D — 32–64 GB, placa 12–24 GB** | Tudo em RAM/VRAM, 81.6 com busca completa de bits | Qwen4-35B-A3B 4 bits + LoRA rank 32 (banyohavlusu23) + SDS/AES, com benchmarks publicados |

**Onde discordo do dossiê:** o dossiê trata o banyohavlusu23 como "candidato, não campeão" — correto, mas subestima o problema: ele não tem benchmarks **e** não tem a tabela Engram. Sem os dois, não dá para comparar velocidade nem qualidade. Por isso ele entra no top-5 da bancada, mas o plano tem que medir os dois antes de qualquer LoRA.

**Onde discordo do documento de 19/12:** a Etapa A diz "8 GPUs H100, 12–36 h, US$ 150–400" como palpite do modelo, não do artigo. Não usar como promessa — a primeira rodada é pequena, no PC, com 81.6 medindo o custo real por camada.---

*Fontes: dossiê r-professor-por-parte-0.md, qwen4-proprio-2026-12-19.md, relatorio-litert-repo-2026-12-23.md. Nenhuma fonte nova inventada.*

— gpt-6.3-astra via GhostCLI · entrada 8105 / saída 1912 tokens
