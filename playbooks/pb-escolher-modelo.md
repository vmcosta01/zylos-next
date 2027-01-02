# Playbook: escolher modelo, quanto gastar e quando parar
**Versão:** 1.0.0 / **Data:** 2026-12-25 / **Runbooks relacionados:** runbooks/rb-zylos-modelos-e-gasto.md, runbooks/rb-zylos-bancada.md

## 1. Quando usar

Use este playbook quando o bot erra, demora ou gasta demais.
Use também quando vai trocar o modelo padrão de um bot.
Use quando uma execução passa do teto de custo ou de tempo.
Use quando um provedor cai e o roteador precisa de reserva.

## 2. Árvore de decisão

| Situação | Faça | Por quê |
|---|---|---|
| Tarefa simples e repetida | Use o modelo mais barato que acerta | Menor gasto por volta |
| Tarefa difícil ou com risco | Use o modelo forte | Menos erro e menos retrabalho |
| Gasto perto do teto | Deixe o zylos trocar para o modelo econômico | A troca acontece uma vez por execução, quando o gasto passa de 80% do teto |
| Ferramenta paga sem saldo aprovado | Aprove o gasto ou pare a execução | Ferramenta paga só roda com saldo aprovado |
| Provedor caiu | Espere 30 s e tente de novo | O provedor fica de lado por 30 s |
| Modelo fraco falhou no meio | Troque para o modelo forte | O conselheiro é chamado automaticamente após 2 falhas de ferramenta seguidas |
| Resposta fora do formato | Mande o esquema de novo | O zylos tenta até 2 novas vezes; na 3ª resposta errada a execução falha |
| Cota do provedor quase cheia | Espere a liberação da cota | O freio bloqueia pela pior janela; se não conseguir medir, também bloqueia |

## 3. Passo a passo de cada caminho

### Caminho A: tarefa simples

1. Escolha o modelo mais barato da lista.
2. Rode a tarefa com `zylos-cli bot executar <NOME> <TAREFA>`.
3. Confira o gasto com `zylos-cli custo`.
4. Se falhar, vá para o caminho B.

### Caminho B: tarefa difícil

1. Escolha o modelo forte.
2. Rode a tarefa com `zylos-cli bot executar <NOME> <TAREFA>`.
3. Se o modelo travar, use o conselheiro.
4. Confira o gasto com `zylos-cli custo`.

### Caminho C: gasto perto do teto

1. Veja o gasto com `zylos-cli custo`.
2. Deixe a execução continuar.
3. O zylos troca para o modelo econômico aos 80% do teto.
4. A execução para ao passar do teto.

### Caminho D: ferramenta paga sem saldo

1. Veja o pedido de gasto na tela.
2. Aprove o valor ou recuse.
3. Se aprovar, a ferramenta roda até o valor aprovado.
4. Se recusar, a execução para.

### Caminho E: provedor caiu

1. Espere 30 s.
2. Rode de novo com `zylos-cli bot executar <NOME> <TAREFA>`.
3. Se ainda falhar, troque o modelo com `/modelo`.

### Caminho F: trocar o modelo padrão

1. Peça a carta de despedida com `/despedida <modelo novo>`.
2. Confira as skills criadas em rascunho.
3. Troque o modelo padrão.
4. Confira com `zylos-cli config show`.

## 4. O que nunca fazer

Nunca use o modelo forte para tarefa simples.
Nunca rode ferramenta paga sem aprovar o gasto.
Nunca ignore o aviso de custo ao trocar de modelo.
Nunca apague o histórico de uma conversa sem ler a carta de despedida.
Nunca suba o teto sem saber quanto já foi gasto.

## 5. Como saber que deu certo

A execução termina com código 0.
O gasto aparece em `zylos-cli custo`.
O modelo econômico aparece no rastro quando o teto passa de 80%.
O conselheiro aparece quando há 2 falhas seguidas.
A carta de despedida vira skills em rascunho.

## 6. Itens cobertos

- 25.1k: roteador de modelos com políticas ordem, custo, latência e tarefa.
- 32.16: roteador por recompensa com memória de tarefas parecidas.
- 34.11: conselho multiprovedor com quórum.
- 34.22: modelo forte planeja, barato executa.
- 35.2: gasto aprovado e contabilizado em código.
- 36.5: teto de custo por laço.
- 37.9: conselheiro após 2 falhas.
- 37.23: trocar modelo no meio da conversa.
- 37.25: modo rápido com aviso de custo.
- 61.6: troca para modelo econômico perto do teto.
- 63.2: freio de gasto pelas janelas de cota.
- 63.3: provedor só está vivo depois de responder de verdade.

Itens 🟡 têm código pronto, mas ainda sem prova em uso real: 34.22, 37.25.

## Ver também

- [Runbook: provedores, escolha de modelo, raciocínio, modo rápido, roteador, limites de gasto, cache de prompt, orçamento (zylos)](../runbooks/rb-zylos-modelos-e-gasto.md)
