# Loyal 6GB e Pack of Pups: o que a Loyal fez com o Qwen e o que serve ao nosso Qwen4

Estudo de 24/12/2026, pedido do Victor. Fontes lidas: cartões e arquivos pequenos dos dois modelos no Hugging Face
(`LoyalAI/loyal-6gb`, `LoyalAI/Pack-of-Pups`: README, `pack.json`, `unpack.py`, patch do llama.cpp), a página da XERJ
sobre o Pack of Pups e o cartão do Ternberry (aidevgen), que mediu o Pack of Pups por conta própria. Análise do
formato conferida no código por nós e por dois modelos da GhostCLI (Opus 5.5 e Fable 5.2). Os pesos grandes ainda não
foram baixados.

## O que a Loyal publicou

| | Loyal 6GB | Pack of Pups |
| --- | --- | --- |
| Base | Qwen3.8-27B (denso) | **Qwen4-35B-A3B** (o nosso alvo) |
| Tamanho | 6,16 GB, um GGUF | 16,05 GB: especialistas 8,71 GB, atenção e partes comuns 2,92 GB, tabela Engram 4,42 GB |
| Como roda | llama.cpp num commit fixo com patch deles | **não há motor local publicado**: só um script que expande tudo para 16 bits (112 GB) para o vLLM |
| Licença | Apache-2.0 | Apache-2.0 |
| Qualidade (números deles) | acima do Qwen original em IFBench e τ³ | 92% da nota média do original; **77% no IFBench** |

**Como treinaram não está publicado.** Não achamos artigo, código de treino nem descrição dos dados. O que segue é o
formato dos pesos, que está no código.

## O formato dos pesos (lido no `unpack.py` e no `pack.json`)

- **Especialistas:** cada peso é −1, 0 ou +1, cinco por byte (1,6 bit). Por cima, uma escala a cada 256 pesos e um
  "passo" de 2 bits a cada 4 pesos, que escolhe entre 4 níveis fixos e é dividido pela raiz de quantos pesos do grupo
  não são zero. Total de **cerca de 2,2 bits por peso**.
- **Rotação:** antes de comprimir, os pesos foram girados (sinais aleatórios e uma transformada de Hadamard em blocos
  de 512). Isso espalha os valores extremos e é o que deixa o ternário possível. O patch do Loyal 6GB mostra o truque
  certo para o motor: **girar a entrada uma vez por bloco, e não os pesos**, e fazer a conta direto nos −1/0/+1 (só
  somas e subtrações). A transformada rápida custa 512 × 9 operações por bloco, quase nada.
- **Tabela Engram** (20,5 bilhões de entradas, na camada 1): também ternária, com uma escala de 16 bits por linha de
  128. Cai de 41 GB para 4,42 GB.
- **Atenção e partes comuns:** 8 bits com escala a cada 128.

## A conferência independente

O aidevgen comparou as respostas do Pack of Pups com as do Qwen4 original: **KLD 0,552 e 71% de primeira palavra
igual**. A nossa régua diz que o ruído do próprio modelo de 16 bits é KLD 0,0149. Ou seja, o Pack of Pups muda muito as
respostas. Isso bate com a queda de 23% no IFBench. O outro modelo do mesmo autor, com mais bits, ficou em 0,201.

## O que aproveitar (dedução nossa)

1. **Rotação antes de comprimir**: entra na busca de bits (Fase 5) como opção para qualquer número de bits, não só
   ternário. Na comunidade há o mesmo truque em 3 bits (ITQ3_S, arXiv 2603.27914), com qualidade perto de 16 bits.
2. **Conta direto nos pesos comprimidos, com a entrada girada**: entra no motor (Fase 3, tarefa 3) ao lado do Q4_K.
3. **Engram ternária**: cai de 11,5 GB em 4 bits para 4,4 GB e caberia na RAM, mas o erro por linha sobe de 7,6%
   para 43,2% (medição no PC, abaixo). Só as respostas dizem se compensa: fica como teste, não como decisão.
4. **Ternário só nos especialistas pouco usados**: a "reserva em 2 bits" da 68.5 pode usar esse formato, mantendo os
   especialistas mais usados em 4 bits.
5. **Não adotar o Pack of Pups como base**: a perda medida (KLD 0,55) está muito longe do nosso critério, e o plano diz
   que "melhor" só vale se ganhar na mesma régua.

## Medição no PC (24/12): os mesmos pesos em vários formatos

Conta sobre os pesos, sem gerar texto: 16 dos 256 especialistas da camada 0 do Qwen4 original em 16 bits, comparados
com cada formato. Detalhes e CSVs em [`medicoes/2026-12-24-formatos/`](medicoes/2026-12-24-formatos/README.md).

| Formato | Bits por peso | Erro relativo nos pesos |
| --- | --- | --- |
| QUASAR Q4_K_M (o nosso 4 bits; é treinado com quantização, então mistura formato e treino) | 4,33 | 8,3% |
| 3 bits com rotação (simulado) | 3,13 | 18,7% |
| 3 bits sem rotação (simulado) | 3,13 | 20,8% |
| QUASAR Q2_K_XL | 2,56 | 27,7% |
| Pack of Pups | 2,16 | 38,6% |
| Ternário puro com rotação (simulado) | 1,66 | 43,4% |

**A receita deles, lida nos pesos:** não há sinal de novo treino dos pesos ternários. Depois da rotação, em cada
bloco de 256 eles zeram os 84 menores e guardam só o sinal dos outros; nenhum sinal foi trocado em relação ao
ternário de menor erro nas 8 matrizes da camada 0 (a tabela Engram é 99,6% igual a ele). As escalas e o passo de 2
bits compensam depois. Com o mesmo tamanho, um ajuste nosso errou menos (33,9%), então a receita pode ser melhorada.

**Conclusão até aqui:** não trocar tudo por ternário. A rotação vale a pena (reduz o erro quase sem custo, mais nos
especialistas difíceis) e o candidato mais promissor é 3 bits com rotação. Erro nos pesos ainda não é qualidade de
resposta: falta gerar texto.

## Próximos testes

1. Quando o motor ler esse formato (Fase 3), rodar o alarme de 32 palavras e a KLD em 512 perguntas, em português e
   inglês, contra o Q4_K_M e o 16 bits.
2. Rodar o Qwen4 com a tabela Engram ternária e, separado, com 3 bits e rotação nos especialistas, comparando as
   respostas com o nosso 4 bits pelo alarme.
3. O Loyal 6GB fica como referência de motor (o patch), não como modelo para nós: é denso, 27B de pesos ativos, lento
   na CPU do PC e não cabe na folga da placa.
