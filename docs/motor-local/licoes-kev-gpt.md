# Duas lições do kev-gpt no nosso Qwen4

Itens 68.9 (memória da conversa) e 78.12 (rascunho por repetição). As lições vêm do estudo de [MichaelAyles/kev-gpt](https://github.com/MichaelAyles/kev-gpt); só as ideias e os números do autor foram usados.

## 1. Comprimir a memória da conversa (68.9)

**Pergunta:** guardar chaves e valores em 8 bits faz o Qwen4 errar em textos longos, cheios de datas, valores e números de processo? No modelo de 8 bilhões do autor, o problema estava nas chaves. A compressão dele não é a do llama.cpp, então isso é motivo para testar, não prova de defeito.

**O llama.cpp aceita tipos diferentes?** Sim. No b13494, só os modelos com MLA e o DeepSeek 4 recusam (`src/llama-context.cpp`). Valores comprimidos exigem *flash attention*, que a versão liga sozinha: por isso todas as formas rodam com `-fa on`, senão a comparação mediria duas mudanças.

### Ensaio na nuvem

Modelo real e pequeno (Qwen3-1.7B Q8_0, arquivo oficial), llama.cpp b13494, só processador, blocos de 4.096 tokens. Serve para testar o roteiro e a régua; não diz como o Qwen4 se comporta. Cada forma foi comparada com f16 e f16.

| Texto | Chaves / valores | Mesma palavra | KL média | Perplexidade |
| --- | --- | ---: | ---: | ---: |
| Autos inventados | f16 / f16, repetida | 99,97% | 0,0000 | 0,00% |
| Autos inventados | q8_0 / q8_0 | 94,87% | 0,0002 | +0,01% |
| Autos inventados | f16 / q8_0 | 95,10% | 0,0001 | -0,01% |
| Autos inventados | q8_0 / f16 | 94,82% | 0,0002 | +0,09% ± 0,03 |
| Texto comum (planos do repositório) | q8_0 / q8_0 | 97,63% | 0,0021 | +0,14% |
| Texto comum (planos do repositório) | f16 / q8_0 | 98,12% | 0,0015 | +0,24% |

- **Neste modelo, comprimir quase não muda as probabilidades.** A única piora de perplexidade maior que a margem de erro foi a das chaves em 8 bits nos autos: 0,09%.
- **A culpa não ficou só nas chaves**, como no modelo do autor. Deixá-las em 16 bits recuperou pouco.
- **"Mesma palavra" engana em autos cheios de números.** Um dígito sorteado não tem como ser previsto: os dez ficam quase empatados, e qualquer mudança mínima troca o primeiro lugar. Por isso ela caiu para 95% com as probabilidades praticamente iguais, e o corte do autor (reprovado com 98,85%, aprovado com 99,46%) não serve para esses autos.

### Com o nosso Qwen4

Na nuvem, com o arquivo de verdade (Q2_K_XL, a revisão usada nas outras medições), só no processador, com os mesmos textos e 8.192 tokens de cada. Cada forma foi comparada com f16 e f16.

| Texto | Chaves / valores | Mesma palavra | KL média | Perplexidade |
| --- | --- | ---: | ---: | ---: |
| Autos inventados | f16 / f16, repetida | 100% | 0,0000 | 0,00% |
| Autos inventados | q8_0 / q8_0 | 86,03% | 0,0005 | +0,01% ± 0,05 |
| Autos inventados | f16 / q8_0 | 85,71% | 0,0005 | +0,02% ± 0,05 |
| Autos inventados | q8_0 / f16 | 86,79% | 0,0005 | +0,03% ± 0,05 |
| Texto comum | q8_0 / q8_0 | 94,28% | 0,0132 | -0,14% ± 0,30 |
| Texto comum | f16 / q8_0 | 94,11% | 0,0131 | -0,34% ± 0,30 |
| Texto comum | f16 / f16, lido em blocos de 256 em vez de 512 | 94,68% | 0,0132 | +0,06% ± 0,32 |

- **Comprimir chaves e valores em 8 bits fica: nada piorou além do ruído.** A perplexidade não subiu mais que a margem de erro em nenhum texto.
- **O texto comum passou do limite provisório** de 0,01 de KL, marcado antes da medição. Por isso entrou a última linha da tabela, que não comprime nada e só muda o tamanho do bloco de leitura: ela deu a mesma diferença, 0,0132. É o quanto este modelo varia com qualquer arredondamento, não efeito da compressão. O limite de 0,01 não serve para texto comum neste arquivo; a régua certa é essa leitura de controle.
- **Deixar as chaves em 16 bits não ajuda**, ao contrário do modelo do autor, e gastaria uns 44% a mais de memória (16 + 8,5 bits por par, contra 8,5 + 8,5; conta, não medida). Não vale fazer.
- **Limites desta medida:** blocos de 4.096 tokens e o arquivo Q2_K_XL. Não mede a resposta final a perguntas nem conversas maiores que isso.

### Como repetir

Precisa de uns 16 GB de RAM livres para o arquivo mapeado: no PC, com 10 a 12 GB livres, a memória cai à trava em segundos. `--no-repack` evita uma segunda cópia dos pesos na memória.

```bash
zylos-bancada autos --eventos 160 --perguntas 5 --texto autos.txt --corpus autos.jsonl
KV="-t 4 -c 4096 -b 512 -ub 512 -fa on --no-repack --chunks 2"
llama-perplexity -m MODELO $KV -f autos.txt -ctk f16 -ctv f16 --save-all-logits base.kld
# uma vez para cada forma
llama-perplexity -m MODELO $KV -f autos.txt -ctk K -ctv V --kl-divergence-base base.kld --kl-divergence
```

O texto comum precisa da própria base. Cada `base.kld` ocupa cerca de 2 GB e se apaga no fim. `Same top p` só se compara entre formas no mesmo texto, nunca com o corte do autor.

## 2. Rascunho por repetição (78.12)

**Pergunta:** quantas palavras (tokens) por passada renderia adivinhar o que vem olhando trechos repetidos do próprio texto?

**Como foi medido:** o código do rascunho do nosso motor (`rascunho.rs`, PR 519) rodou sobre 168 respostas diferentes já gravadas no PC em 26 e 27/12 (PR 520), com o vocabulário do Qwen4 e sem rodar o modelo. A conta supõe que o modelo escolheria as mesmas palavras. Abaixo, com sequências de 2 a 4 tokens e até 4 propostos:

| Texto | Respostas | Tokens | Tokens por passada | Propostos que servem |
| --- | ---: | ---: | ---: | ---: |
| Raciocínio | 168 | 10.810 | 1,23 | 34% |
| Fatos raros (conversa) | 55 | 6.008 | 1,21 | 35% |
| Código em Rust | 17 | 156 | 1,18 | 38% |
| Extração em JSON | 18 | 683 | 1,40 | 37% |
| Resumo | 26 | 1.005 | 1,54 | 56% |
| Conta (repete o raciocínio) | 23 | 823 | 1,61 | 40% |

Classificação e chamada de ferramenta têm respostas de um token no arquivo, então não entram.

**O que isso diz:**

- Em texto que copia, o ganho bate com o do autor (1,45 a 1,91). Em conversa, o nosso ficou acima do dele (1,05 a 1,12).
- Tokens por passada não é velocidade: conferir cada token proposto também custa. O recurso só compensa se conferir um token custar menos que a coluna da direita, em relação a uma passada normal: 34% no raciocínio, 56% no resumo.
- **No nosso Qwen4, conferir um token custou de 34% a 40% de uma passada** (`llama-bench`, 5 tokens contra 1, 50 repetições, duas vezes, nuvem com 4 núcleos). No Qwen3-1.7B tinha custado 18%; a explicação provável é que, no Qwen4, cada token chama especialistas diferentes.
- Com esse custo, a conta `tokens / (passadas + custo x propostos)` diz que o rascunho por repetição **não acelera conversa nem raciocínio** (de -3% a +1%) e **acelera resumos em uns 11% a 17%**. Só vale ligado quando a resposta copia o pedido.
- Sequências de 1 a 3 rendem mais por passada (1,33 no raciocínio), mas só 19% dos propostos servem. Até 8 propostos, em vez de 4, quase não muda o ganho e dobra o desperdício. **2 a 4, com até 4 propostos, é a melhor escolha das quatro testadas.**

**O que falta:**

- O custo de conferir no PC, com `llama-bench -m MODELO -t 8 --repack 0 -p 1,2,5,1,5 -n 0 -r 50`: o custo é `(tempo de 5 / tempo de 1 - 1) / 4`, pela mediana. Outro processador, ou parte do modelo na placa, muda o número.
- Respostas longas que citam documentos. As gravadas são curtas. As perguntas de transcrição dos autos inventados dão esse material.
