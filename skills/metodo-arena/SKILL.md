---
name: metodo-arena
version: "1.0.0"
author: zylos
origem: pstack (MIT; F34.9)
license: MIT
description: "Compara soluções separadas quando a decisão é cara de desfazer: gera candidatos independentes, escolhe a melhor como base e aproveita o bom das outras."
metadata:
  zylos:
    tags: [metodo, arena, candidatos, enxerto, decisão]
    related_skills: [metodo-principios, metodo-raio-de-impacto, metodo-bloco-provado]
---
# Método Arena

## Quando usar

Use quando a decisão é cara de desfazer e há várias formas plausíveis de resolver.
Use quando o custo de escolher errado é alto e dá para comparar candidatos lado a lado.

Não use quando há um jeito óbvio de fazer. Não use para tarefa mecânica de um passo.
Não use quando o pedido ainda não tem intenção clara: primeiro reescreva o pedido.

## Regras

- Escreva o contrato e a rubrica antes de gerar qualquer candidato.
- Cada candidato trabalha em conversa nova e pasta própria, sem ver os outros.
- Um candidato que cai não para a rodada: siga com os restantes.
- O juiz não escreveu nenhum candidato.
- Enxerte no máximo duas coisas de cada perdedor.
- Nenhum enxerto entra sem prova final executando.

## 1. Enquadrar

Escreva o contrato: o que a solução deve fazer, o que não deve fazer e o que conta como pronto.
Escreva a rubrica com de 3 a 6 critérios, cada um com o que vale nota alta e o que vale nota baixa.
Se não conseguir escrever a rubrica, o pedido está ambíguo: reescreva o pedido e recomece.

## 2. Gerar candidatos

Abra uma conversa nova para cada candidato, com a mesma tarefa e a mesma rubrica.
Dê a cada um uma pasta própria, separada das demais, para escrever o resultado.
Proíba cada candidato de ver o trabalho dos outros.
Se um candidato falhar ou não entregar, siga com os restantes e registre a queda.

## 3. Julgar

Escolha um juiz que não escreveu nenhum candidato.
O juiz nota cada candidato critério a critério, contra a rubrica, sem nota única por sensação.
Se o juiz e você concordam na base, a escolha está confirmada.
Se divergem, revise a rubrica: ou há viés, ou a rubrica é ambígua. Ajuste a rubrica e julgue mais uma vez.
Se ainda divergirem, siga com a base mais fácil de estender e registre a divergência.
Prefira como base a solução que um mantenedor futuro estende sem quebrar as invariantes.

## 4. Enxertar

Percorra cada perdedor uma vez, na ordem em que foram gerados.
De cada perdedor, escolha no máximo duas coisas que valem a pena trazer.
Reescreva cada coisa para caber na base, em vez de copiar o trecho inteiro.
Se a coisa não caber sem quebrar a base, descarte e registre o motivo.

## 5. Verificar

Rode a prova final sobre a base já com os enxertos.
Se a prova falhar, corrija o enxerto ou retire-o e rode de novo.
Só entregue quando a prova passar com os enxertos aplicados.

## 6. Ler o conjunto

Se os candidatos convergem forte, há consenso: não enxerte nada e entregue a base.
Se divergem totalmente, o pedido está ambíguo: reescreva o pedido e recomece.

## Entrega

Entregue a base escolhida, com o porquê.
Liste cada enxerto com a origem, o perdedor de onde veio.
Liste os rejeitados, com o motivo de cada um.
Liste as quedas de candidatos, se houver.

## Autoconferência

- [ ] Contrato e rubrica de 3 a 6 critérios foram escritos antes dos candidatos.
- [ ] Cada candidato trabalhou em conversa nova e pasta própria, sem ver os outros.
- [ ] O juiz não escreveu nenhum candidato.
- [ ] A nota foi critério a critério, contra a rubrica.
- [ ] Cada perdedor rendeu no máximo dois enxertos, reescritos para a base.
- [ ] A prova final rodou e passou com os enxertos aplicados.
- [ ] A entrega nomeia a base, o porquê, os enxertos com origem e os rejeitados.
