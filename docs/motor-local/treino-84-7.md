# 84.7: teste curto de ensino do Qwen4

Medido em 28/12/2026. **Resposta: dá para ensinar o Qwen4-35B-A3B numa placa de 6 GB com 24 GB de RAM, sem alugar máquina. Aprender sem esquecer nada ainda não foi alcançado.**

## Com o que foi feito

- Modelo: QUASAR Q4_K_M (GGUF, 4 bits), o mesmo das medições do motor. Nenhum modelo novo foi baixado.
- Oficina: Unsloth 2026.12.17, isolado e fora do sistema. O plano previa o Soup, mas nele não achamos nenhum passo completo registrado com este modelo.
- Treino: LoRA só na atenção (posto 8, alfa 16), lote de 16 frases curtas. O que não cabe na memória é lido do SSD a cada passo.
- Dados: 8 fatos inventados, cada um com 4 perguntas. A prova usa perguntas escritas de outro jeito.
- Travas: encerrar a 85 °C, com menos de 300 MB de RAM livre por 10 s ou acima de 40 GB comprometidos.

## Números

| | Sem treino | 156 passos, só fatos | 50 passos, com perguntas comuns | 110 passos, com perguntas comuns |
|---|---|---|---|---|
| Resposta livre: fatos novos | 0/8 | não medido | 2/8 | **6/8** |
| Resposta livre: já sabia | 6/6 | não medido | 6/6 | 6/6 |
| Resposta livre: controle fora do treino | 13/14 | não medido | não medido | 12/14 |
| Múltipla escolha: fatos novos | 3/8 | 8/8 | 8/8 | 7/8 |
| Múltipla escolha: já sabia | 4/6 | 4/6 | 6/6 | 6/6 |
| Múltipla escolha: controle | 11/14 | não medido | 14/14 | 13/14 |
| Perda em 3 frases comuns (menor é melhor) | 1,63 / 2,90 / 1,43 | 2,81 / 7,09 / 1,61 | 1,57 / 2,89 / 1,25 | 2,61 / 3,10 / 1,21 |
| Tempo de treino | | 75 min | 23 min | 51 min |
| Temperatura máxima | | 70 °C | 71 °C | 70 °C |
| Pico da placa inteira | | 5,8 GB | 5,8 GB | 5,8 GB |
| Menor RAM livre no treino | | 4,8 GB | 4,3 GB | 6,2 GB |

O LoRA virou GGUF e funcionou no llama.cpp b13494. A resposta livre foi medida ali, com temperatura 0.

## O que isso mostra

- **Só fatos novos no treino estraga o resto.** Na rodada de 156 passos, "Paris" deixou de ser a primeira escolha para a capital da França.
- **Misturar perguntas comuns ajuda, mas não basta.** Com 110 passos, o modelo trocou os autores de Romeu e Julieta e de Os Lusíadas por nomes inventados.
- **Múltipla escolha engana.** Com 50 passos, deu 8/8 na múltipla escolha e 2/8 ao escrever a resposta. A prova do 84.4 precisa ser de resposta livre.

## Limites

Foi uma rodada por configuração, com 28 perguntas. Diferença de um acerto pode ser acaso. Os passos, a taxa e a mistura mudaram juntos entre a primeira rodada e as outras, então não dá para dizer qual pesou mais. Não foram medidos fatos longos, correções reais nem treino dos especialistas.

## Armadilhas

- O Unsloth acumula 2 gradientes por padrão, o que dobra a leitura do disco. Use `gradient_accumulation_steps=1`.
- Com as camadas no disco, a RAM livre foi a quase zero logo na hora de `set_peft_model_state_dict`. Copiar os pesos direto para os parâmetros do LoRA não teve o problema.
- Medir a opção separada do espaço ("Resposta: " e "Paris") muda os tokens e derruba a nota. O espaço fica junto da opção.
