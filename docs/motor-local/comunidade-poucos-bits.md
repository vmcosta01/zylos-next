# O que a comunidade já fez com o Qwen4-35B-A3B em poucos bits (24/12/2026)

Levantamento pedido pelo Victor em 24/12 ("sempre pesquisar o que a comunidade já fez").
Fontes: cartões dos modelos no Hugging Face e o repositório público de medições
lifeidle/qwen4-35b-a3b-benchmarks (150 linhas, 50 motores). Leitura das fontes feita
por GPTAstra via GhostCLI; conferência e resumo aqui. Separamos o que **foi publicado**
(número de quem mediu) do que **nós deduzimos**.

## 1. Qualidade por tamanho (publicado)

KLD = quanto a resposta se afasta do original (menor é melhor). Nosso piso de ruído com o
original em BF16 é 0,0149.

| Quem | Formato | Bits | KLD | Observação |
| --- | --- | --- | --- | --- |
| UkisAI (Swift) | Q4_K_M dinâmico | 4 | 0,049 | imatrix + bits por tensor |
| SolsticeAI | UD-Q4_K_M-Plus | 4 | 0,040 | mapa por sensibilidade, +5 GB |
| SolsticeAI | Q4_K_M comum | 4 | 0,091 | mesma família, sem o mapa: o dobro do erro |
| UkisAI | Q3_K_XL | 3 | 0,082 | |
| UkisAI | Q2_K_XL | 2 | 0,147 | |
| TernaryNet | T-Qwen4 9,8 GB | 2,31 | 0,271 | ternário + 5 níveis em 42% dos especialistas |
| TernaryNet | T-Qwen4 8,9 GB | 2,10 | 0,315 | |
| jbk958 | ternário GPTQ + adaptador | ~1,6 nos especialistas | 0,329 | adaptador recuperou 0,528 → 0,329 |
| Unsloth | UD-IQ1_S | ~2,1 | 0,319 | |
| Loyal Pack of Pups | ternário | ~2,2 | 0,552 | medido por aidevgen (Ternberry) |
| aidevgen | Durian | ? | 0,201 | |

Em notas de tarefas (TernaryNet, média de 6 provas): original 87,6; 9,8 GB 83,6;
IQ1_S 76,3 (a do 8,9 GB não foi lida). jbk958: MMLU cai ~9 pontos e aritmética de vários passos sofre mais.

## 2. Técnicas que se repetem (publicado)

1. **Bits diferentes por papel, nunca iguais em tudo.** Todos os bons fazem isso: especialistas
   baixos; atenção, especialista compartilhado, cabeça e embeddings altos; roteadores em F32;
   `hc_*`, `ssm_beta_alpha`, `ple_conv1d` em BF16 (SolsticeAI).
2. **Mapa por sensibilidade** reduz o erro pela metade no mesmo número de bits (0,091 → 0,040).
3. **Tabela de n-gramas (Engram) em bits mais altos** que o corpo (IQ4_NL a Q8_0); quem a
   pôs em 2 bits (Ternberry, Q2_0) a lê do SSD sob demanda e usa 13,5 GB de RAM.
4. **Rotação Hadamard** (bloco 512) aplicada na entrada em tempo de execução, sem
   desfazer nos pesos (Ternberry, Loyal 6GB).
5. **GPTQ ponderado pelo roteamento** e **correções baratas depois** (ganho por camada +
   adaptador pequeno treinado contra o original): a maior melhora de qualidade dos ternários.
6. **Cabeça MTP** dá +18% a +41% de velocidade sem arquivo extra; aceitação 72–94%.
7. **Cache de especialistas na placa**: llama.cpp numa 3060 12 GB foi de 37 para 60 tok/s;
   numa V100, 34 tok/s sem cache, 52 com 8 GB, 64 com 16 GB (ganho para em ~16 GB).
8. **Kernel pesa mais que formato**: o mesmo IQ1_S foi de 178 para 280 tok/s só trocando kernel.
9. **Destilação por módulo** (Swift): especialistas treinados para tarefa, atenção presa ao
   original. Único caso publicado de treino depois de comprimir.

## 3. Máquinas parecidas com a do Victor (publicado)

| Placa | Motor | Formato | tok/s |
| --- | --- | --- | --- |
| RTX 4060 Laptop 8 GB | Ada (Rust + CUDA próprio) | UD-IQ4_XS | 53,5 (código longo, 64K) |
| RTX 4070 Laptop 8 GB + 16 GB | Atomic Engine | IQ2_XS | 62,8 |
| RTX 3070 Ti 8 GB + 32 GB | Atomic Engine | Q4_K_M | 70–82 |
| RX 7600 8 GB + 60 GB | llama.cpp | Q4_K_XL, tudo MoE na CPU | 24–31 |
| **RTX 3050 6 GB + 24 GB (nosso)** | llama.cpp b13494 | Q4_K_M | **22,1** (24–29,6 com MTP) |

Ninguém publicou números com 6 GB de placa.

## 4. O que deduzimos para o nosso Qwen4

- Ternário puro não serve como alvo principal: o melhor ternário publicado (0,27) fica
  5 vezes pior que um 4 bits bem feito (0,049). Bate com nossa medição no PC
  (erro 38–43% contra 8% do Q4_K_M).
- O caminho com mais ganho barato é o da tabela 1: **4 bits com mapa por sensibilidade**,
  rotação, partes sensíveis em BF16 e Engram ≥ 4 bits. Candidato de segunda linha:
  3 bits rotacionado nos especialistas frios.
- Para velocidade, o que mais pesa na nossa máquina é **cache de especialistas na placa +
  kernel próprio + MTP**. Um motor em Rust já chegou a 53 tok/s em 8 GB (Ada), o que
  indica que 22 tok/s no llama.cpp não é o teto da nossa máquina.
- Treino depois de comprimir (adaptador pequeno, destilação por módulo) é onde ternários
  e 2 bits recuperam qualidade. Entra na Fase 6 (nuvem), não antes.

## 5. O que falta

- Testar respostas (não só pesos) com Engram ternário e com especialistas de 3 bits
  rotacionados, no nosso motor (Fase 3 → 4/5).
- Ler o código do Ada e do Atomic Engine se forem abertos (não conferido).
