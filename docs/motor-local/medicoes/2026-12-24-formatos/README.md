# Formatos de compressão sobre os pesos do Qwen4 (24/12/2026)

Quanto cada formato estraga os pesos do Qwen4-35B-A3B original, em 16 bits. É uma conta sobre os pesos, só na CPU. **Nenhum modelo gerou texto**, então aqui não há medida de qualidade das respostas.

## Conclusões

1. **Não vale trocar tudo por pesos ternários com base nestes dados.** Nos especialistas, o Pack of Pups erra 38,6%, contra 8,3% do Q4_K_M que já usamos, com metade dos bits.
2. **A rotação antes de comprimir ajuda e quase não custa espaço.** Em 3 bits, o erro cai de 20,8% para 18,7%, e o do pior especialista, de 23,4% para 18,7%.
3. **Um candidato a testar é o de 3 bits com rotação.** Ele usa 28% menos bits que o Q4_K_M nos especialistas, com pouco mais que o dobro do erro.
4. **A tabela de n-gramas ternária não é ganho certo.** Ela ocupa 62% menos que a nossa em 4 bits, mas o erro sobe de 7,6% para 43,2%. Só um teste com o modelo rodando diz se isso pesa nas respostas.
5. **Nas partes que conferimos, os −1, 0 e +1 da Loyal saem de uma regra simples aplicada ao original**, sem sinal de novo treino (veja abaixo).

## Especialistas da camada 0

São 16 dos 256 especialistas (0, 16, 32, ..., 240), com `gate_up` e `down` somados em um só erro por especialista (no CSV, estão separados). O erro do peso é ‖W−Ŵ‖/‖W‖. Os bits por peso vêm do tamanho dos dados em cada arquivo ou, nas simulações, da conta do formato.

| Formato | Bits por peso | Erro médio | Pior especialista |
| --- | --- | --- | --- |
| Q4_K_M do QUASAR (nosso) | 4,33 | **8,3%** | 8,8% |
| Q4_0 do llama.cpp sobre o original | 4,50 | 9,2% | 9,9% |
| Simulação: 4 bits com rotação | 4,13 | 10,0% | 10,0% |
| Simulação: 4 bits sem rotação | 4,13 | 11,3% | 12,9% |
| Simulação: 3 bits com rotação | 3,13 | **18,7%** | 18,7% |
| Simulação: 3 bits sem rotação | 3,13 | 20,8% | 23,4% |
| Q2_K_XL do QUASAR (nosso) | 2,56 | 27,7% | 29,2% |
| Simulação: formato da Loyal, ajustado para o menor erro | 2,16 | 33,9% | 34,0% |
| **Pack of Pups (Loyal)** | 2,16 | **38,6%** | 38,6% |
| Simulação: ternário com rotação, sem o passo de 2 bits | 1,66 | 43,4% | 43,4% |
| Simulação: ternário sem rotação | 1,66 | 45,7% | 48,5% |

- Nesta camada, o "Q4_K_M" mistura Q4_K (`down`) e IQ4_XS (`gate` e `up`). O "Q2_K_XL" usa IQ2_S.
- O erro na saída, com 256 entradas gaussianas por matriz, ficou igual ao do peso (diferença de até 0,3 ponto na média). Isso é esperado com entradas aleatórias; entradas reais podem dar outro resultado.
- O passo de 2 bits da Loyal compensa em erro: no formato deles, sai de 43,4% para 33,9% por meio bit a mais.

## Tabela de n-gramas, fragmento 0

São 1.250.028 linhas de 128 valores; o erro é calculado por linha.

| Formato | Bits por valor | Tabela inteira | Erro médio | Percentil 99 |
| --- | --- | --- | --- | --- |
| IQ4_NL do QUASAR (nosso) | 4,50 | 11,52 GB | **7,6%** | 8,8% |
| Simulação: 4 bits uniforme | 4,13 | 10,56 GB | 9,9% | 13,4% |
| Pack of Pups (Loyal) | 1,73 | 4,42 GB | 43,2% | 49,0% |
| Simulação: ternário de menor erro | 1,73 | 4,42 GB | 43,2% | 49,0% |

## Como a Loyal fez essa parte

- **Tabela de n-gramas:** nas primeiras 200 mil linhas, 99,6% dos valores são iguais aos de um ternário de menor erro calculado por nós sobre o original, e a escala bate. É arredondamento direto.
- **Especialistas:** conferimos 8 matrizes da camada 0 (`down` e `gate_up` dos especialistas 0, 16, 32 e 48). Depois da rotação, em cada bloco de 256 pesos, **exatamente 84 viram zero, e são os 84 menores** do original (em mais de 99,9% dos blocos). Nenhum dos 8,5 milhões de pesos restantes trocou de sinal.
- **O que isso indica:** um novo treino desses pesos provavelmente teria mudado sinais ou a escolha dos zeros, e isso não aparece. Não sabemos se as escalas, os passos, as outras camadas ou a atenção foram treinados.
- **Há folga no formato:** com os mesmos 2,16 bits, nosso ajuste chegou a 33,9% de erro, contra 38,6% deles. Eles podem ter escolhido outro critério que não o menor erro do peso.

## Como foi feito

- **Arquivos:** Pack of Pups e Loyal 6GB inteiros, com as 150 assinaturas SHA-256 conferidas; do Qwen4 original, só os 3 arquivos necessários. O Loyal 6GB foi só baixado, não analisado.
- **Pack of Pups:** reconstruído com a mesma conta do `unpack.py` deles.
- **Simulações:** 3 e 4 bits com escala a cada 128 pesos, e ternário nos especialistas a cada 256, buscando o menor erro. A rotação é a mesma da Loyal (Hadamard de 512). As contas de bits consideram escalas de 16 bits.
- **Prova das simulações:** em dados aleatórios, os erros ficaram perto do esperado pela teoria (3 bits 0,19; 4 bits 0,10; ternário 0,43).

## Limites

- **O QUASAR passou por treino para compressão (QAT).** O erro dele soma o do formato com qualquer mudança desse treino, e não separamos os dois.
- **Só a camada 0 e 16 especialistas.** Outras camadas podem ser mais ou menos sensíveis.
- **Erro de peso não é qualidade de resposta.** Ele serve para escolher o que testar.

## Próximos testes

1. Rodar o modelo com só a tabela de n-gramas em ternário e medir a mudança nas respostas (KLD), em português e inglês.
2. Fazer o mesmo com os especialistas em 3 bits com rotação, contra o Q4_K_M.
3. Repetir a conta em camadas do meio e do fim.

Dados em `especialistas.csv` e `ngramas.csv`. A contagem de valores iguais, zeros e sinais foi feita à parte e não está nos CSVs.
