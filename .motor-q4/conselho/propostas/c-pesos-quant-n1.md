<!-- modelo: qwen/qwen4-35b-a3b -->
<!-- revisado por: claude-fable-5.2 (GhostCLI) - veredito: OK -->
# Pesos-quant — minha proposta independente

## 1. O que fazer

Ordem, sem pular:

1. **Medir o BF16 original antes de tocar em qualquer bit**, em três eixos: KL, **concordância de roteamento** (o top-8 experts é o mesmo?) e **taxa de aceitação do MTP**. Sem essa linha de base, "melhor que" não significa nada.
2. **81.1 (gabarito em Rust)** primeiro. Sem segunda referência independente, todo número depois disso é opinião.
3. **Formato de arquivo nosso**: bits por tensor, PLE (tabela de n-gramas) em arquivo separado, KV q8_0, cabeçalho com a receita embutida.
4. **81.6 (busca automática de bits)** usando 81.2 como juiz.
5. **QUASAR estendido a MoE** (Etapa A) numa rodada pequena de nuvem antes de qualquer rodada grande.
6. **SDS + AES** com traços nossos, e **SoloSpec** (adaptador liga/desliga por passada) + **MTP** como primeiro rascunhador.
7. **81.4, 81.5, 81.8** junto do motor.

## 2. De quem copiar

- **llama.cpp (MIT)**: formato GGUF, mmap, kernels AVX2, imatrix. Copiar o *formato*, não o motor.
- **LiteRT google-ai-edge (Apache-2.0, declarado no relatório)**: as referências lentas do 81.1, `moe_placement.h` (81.4), `guard` (81.2), `auto_quant` (81.6).
- **QUASAR-QAT (Apache-2.0, declarado)**: o laço de destilação do compressor.
- **Unsloth / AutoRound**: copiar a *ideia* (imatrix, calibração code/math). Licença do código a conferir antes de copiar qualquer linha.
- **banyohavlusu23 (Apache-2.0) e o dataset CC-BY-4.0**: copiar a *estrutura* do arquivo (PLE fora, KV q8_0), não o conteúdo.

Motor e formato em Rust; treino em Python, fora do sistema.

## 3. Número esperado e contra qual variante

Bater **UD-IQ4_XS (20,5 GB, KLD 0,0532)** em qualidade por byte e **APEX (21,3 GB, PPL 6,527)** em PPL. Meta honesta: **≤ 22 GB de backbone+atenção**, PLE em IQ4_NL/Q5_1 **fora do arquivo**, **KLD ≤ 0,045**, **concordância de top-8 ≥ 95%** vs BF16. Não prometer 15 tok/s.

## 4. Principal risco

Não é a qualidade média — é o **roteamento**. 256 experts × 40 camadas, 8 escolhidos: um erro pequeno em cada expert muda *quem* é escolhido, e a resposta desaba de forma não-linear. O PPL quase não se move; o uso muda. Segundo risco: a PLE de 20,5 B só tem RMSE medido, nunca impacto de comportamento.

## 5. Como provar na bancada (critério que falha se estiver errado)

- **Concordância de roteamento** em 64 janelas × 512 tokens. Se a quantização é boa, ≥ 95%; se é sorte, cai **antes** do PPL se mexer.
- **Ablação**: desligar cada peça nossa (rotação Hadamard, busca de bits, política por papel) e mostrar que a métrica piora. **Se desligar não muda nada, a contribuição é falsa.** Este é o teste que mais reprova.
- **81.1**: erro injetado de propósito tem que ser apontado na camada certa.
- **81.2**: compressão exagerada de propósito tem que ser reprovada.
- Tudo **pareado**, mesma semente, mesma entrada. Sem pareamento não há z.
- **Aceitação do MTP por nível de bits** — ninguém mediu isso, e é barato.

## 6. Faixas de máquina

- **(A) 8 GB, sem placa**: o Qwen4 não cabe, ponto. Aqui entra o nosso **estudante destilado** (1,5–4 B, 4 bits). É o estudante, não o 35 B, que cumpre "cabem em qualquer computador".
- **(B) 16 GB**: Qwen4 em 2–3 bits + PLE no SSD (lento), ou o estudante de 7–8 B.
- **(C) 23,7 GB + 6 GB (PC do usuário)**: backbone 4 bits na RAM, PLE no SSD com cache de linhas quentes, placa só para prefill + MTP + atenção, com trava de processo único e **desligamento automático da placa se ela falhar** (ela já deu tela azul).
- **(D) 32–64 GB, 12–24 GB**: tudo na RAM, PLE em Q8_0, placa com atenção + compartilhado + MTP. É aqui que se mede velocidade de verdade; a receita extraída depois é aplicada em C.

## Onde discordo do dossiê

1. **r-0 se contradiz**: propõe meta KLD ≤ 0,035 e diz que isso supera o 0,0375 do Q4_K_XL — não supera. E pede ≤ 22 GB com a tabela em IQ4_NL, mas a própria aritmética dele dá 23,66 + 11,52 ≈ 35 GB. Os 22 GB só fecham se a PLE sair do arquivo.
2. **r-1 chama banyohavlusu23 de "melhor publicado"**. Não é: sem benchmark não há estado da arte, há formato. Ele é o **piso de distribuição**; o teto a bater é o UD-IQ4_XS medido.
3. **r-0 quer treinar os 256 experts roteados e destilar roteadores**. Discordo. Roteador é barato em bytes e frágil em KL (0,86 → 0,89–1,02 já em Q8). **Congelar e pôr em 8 bits custa quase nada e remove o risco.** Treinar roteador é a peça com maior chance de piorar e menor chance de pagar.
4. **15 tok/s no PC-alvo é otimismo.** O ganho real vem do **AES** (metade dos tokens) e do **MTP** (3,46 tokens/passo), não de tok/s bruto. Prometer tok/s aqui é prometer o que a gente não controla.

## Como cada professor entra

| Professor | Papel | Prova de que ajudou |
|---|---|---|
| **Fable** | Traços de código/depuração (PT e EN) | taxa de compila/teste dos traços |
| **Sonnet** | Português, ferramentas do zylos, estilo | corpus dourado PT não regride |
| **GPT-6 Astra** | Raciocínio longo + regressão em PT | queda ≤ 0,5 pp no PT |
| **Opus** | Juiz final e revisor do gabarito 81.1 | erro injetado pego |

**Regra que falta nos dois dossiês:** juiz nunca é a única prova. O portão objetivo é compilar, testar e medir. E se os juízes discordarem entre si, o portão é ruído — medir a concordância entre eles antes de usar.

## Como ficamos melhores que o candidato

Mais tensores medidos (não só 220 em F16), **PLE quantizada com impacto de comportamento medido** (não só RMSE), avaliação pareada publicada, roteador protegido em 8 bits, e um arquivo que não se estraga (81.8).

— qwen/qwen4-35b-a3b via NVIDIA · entrada 14098 / saída 5334 tokens


---
Revisao (claude-fable-5.2):
VEREDITO: OK
- r-0: meta KLD ≤ 0,035 não supera o 0,0375 do UD-Q4_K_XL como ele sugere; e ≤ 22 GB com PLE em IQ4_NL (11,52 GB) não fecha com a aritmética dele (23,66 + 11,52 ≈ 35 GB) — só fecha se a PLE sair do arquivo.
- r-0: meta PPL ≤ 6,6 é mais fraca que o 6,527 do APEX que ele cita; e meta HumanEval ≥ 90% usa o 90,9% do Edge0 int4 sem fonte no material.
- r-0: "Gen-3.2: 189/240 contra 174/240" e "7B: 74,1% → 75,2% com 47% menos texto" estão corretos, mas ele atribui o 47% ao AES sem citar o 7B do material (material diz 7B: 74,1% → 75,2% com 47% menos texto — ok).
- r-1: "Q4_K_M do rico03 empata com o original no GPQA (81,8%)" — material diz Q4_K_M do QUASAR empata 81,8%; rico03 é outro repo, confusão menor.
- r-1: "accuracy_quant.py não quantiza" e "greedy_fill → exchange_repair → frontier_repair" — correto, mas ele omite que o ganho > 2,5% é do bruto, não do final.
- c: "UD-IQ4_XS 20,5 GB, KLD 0,0532" e "APEX 21,3 GB, PPL 6,527" corretos; meta KLD ≤ 0,045 é mais fraca que o 0,0375 do Q4_K_XL, mas ele não promete superá-lo — ok.
- c: "concordância de top-8 ≥ 95%" e "64 janelas × 512 tokens" são metas inventadas (não no material), mas apresentadas como meta, não como fato — ok.
- c: "PLE em IQ4_NL/Q5_1 fora do arquivo" — material diz IQ4_NL 11,52 GB e Q5_1 15,36 GB, ok; mas ele não distingue que Q5_1 é 15,36 GB, não 11,52.
- Todos: nenhum inventou fonte inexistente; os números principais (56,8 B, 3 B ativos, 40 camadas, 256 experts, 8+1, PLE ~20,5 B, 23,7 GB RAM, RTX 3050 6 GB, sm_86, AVX2) conferem com o material.

— claude-fable-5.2 via GhostCLI · entrada 14267 / saída 611 tokens
