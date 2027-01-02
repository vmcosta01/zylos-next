# POT: medir e calibrar juízes
**Versão:** 1.0.0 / **Data:** 2026-12-25 / **Runbook relacionado:** runbooks/rb-zylos-avaliacao-juizes.md

## 1. Propósito
Medir se os juízes do zylos acertam o que dizem.
Um juiz é um modelo que julga uma resposta ou uma execução.
O juiz de objetivo confere a resposta contra as evidências de ferramenta da execução.
O juiz de "preso" diz se o agente gira em falso.
O juiz imutável julga uma entrega de agente pelo commit.
Este procedimento mede o acerto de cada juiz e guarda a saída.

## 2. Quando executar
Execute quando um juiz mudar de modelo ou de regra.
Execute quando um juiz passar a ser usado em produção.
Execute quando uma medição anterior ficar velha.
Não execute sem modelo real.

## 3. Procedimento
1. Escolha o juiz a medir.
2. Escolha o modelo que julga.
3. Rode o juiz no conjunto de casos.
4. Guarde a saída literal de cada caso.
5. Calcule a matriz de acerto.
6. Guarde a matriz com o nome do juiz e do modelo.

## 4. O que é medido
| Medida | O que é |
|---|---|
| Matriz de acerto | Casos certos e errados do juiz |
| Precisão | Dos casos que o juiz aprovou, quantos estavam certos |
| Revocação | Dos casos certos, quantos o juiz aprovou |
| Limiar | O valor que separa aprovar de reprovar |
| Juiz de objetivo | Resposta com evidência de ferramenta |
| Juiz de "preso" | Agente girando em falso |
| Juiz imutável | Entrega julgada pelo commit |

## 5. Metas
O pacote não traz meta numérica para os juízes.
O pacote não traz metanumérica para os juízes.
A meta é medir com o modelo de resumo real dos bots.
A meta é medir os juízes com modelo: o de "preso" (52.5) e os do F36.

## 6. Registro
Guarde a saída literal.
Nunca estime número.
Guarde o nome do juiz.
Guarde o nome do modelo.
Guarde a data da medição.
Guarde a matriz completa.

## 7. Armadilhas
Não use o mesmo modelo que agiu para julgar.
Não use o mesmo conjunto para escolher e para medir.
Não confunda falha do juiz com falha do candidato.
Falha do juiz não conta como falha do candidato.
Não meça sem modelo real.

## 8. Itens cobertos
- 65.10: Juízes medidos com matriz de acerto. Cada juiz (preso 52.5, revisão F50, candidato)
- 52.5: Juiz de "preso" (módulo novo que reusa a chamada do conselheiro): só abre depoi…
- 63.8: Juiz imutável nas entregas de agente
- 32.3: Juiz de objetivo por evidência
- 36.2: Falha do juiz não conta como falha do candidato
- 33.4: Portão de avaliação = laço da 34.18 com `heldout` e juiz diferente

## Ver também

- [Runbook: juízes, portão de regressão, bateria, experimentos, medição de harness (zylos)](../runbooks/rb-zylos-avaliacao-juizes.md)
