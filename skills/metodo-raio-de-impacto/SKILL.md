---
name: metodo-raio-de-impacto
version: "1.0.0"
author: zylos
origem: pstack — blast-radius (MIT; F34.9)
license: MIT
description: "Confere se uma mudança é segura e o que mais ela pode afetar no sistema, provando com código real o fato de que ela depende."
metadata:
  zylos:
    tags: [metodo, impacto, seguranca, verificacao]
    related_skills: [metodo-principios, metodo-corrigir-defeito, metodo-refatorar, metodo-registro-decisoes]
---
# Raio de impacto

## Quando usar

Use antes de dizer que uma mudança é segura, antes de juntar um PR, ou quando a mudança toca formato, rede ou banco.

Não use para mudança puramente cosmética sem tocar comportamento, formato ou dado.

## Regras

- Afirmação sem prova não conta. O mínimo é rodar código que chama o código real.
- Escala de certeza: 1) você disse; 2) apontou `arquivo:linha`; 3) mostrou que o caso ruim não alcança; 4) rodou script ou teste que chama o código real; 5) reproduziu no app. Exija o degrau 4 no mínimo.
- Olhe onde a busca de texto não alcança: JSON gravado, coluna de banco, formato na rede, configuração, quem consome fora do repositório.
- Risco sem lugar, chance e custo não é risco. Diga os três.

## Passos

1. Leia o diff (`git.diff`). Descreva o que a mudança faz em uma frase.
2. Ache o fato único de que a segurança depende. Se forem vários, divida a mudança; se ela não se divide, prove cada um.
3. Comece por `codigo.impacto` e `codigo.ligacoes` para mapear quem chama e quem é chamado. Depois procure onde a busca de texto para: JSON, coluna, rede, configuração, consumidor externo.
4. Prove o fato rodando código (`codigo.executar` ou `testes.rodar`) que chama o código real, não uma cópia. Se o degrau 4 falhar, suba para o 5.
5. Liste riscos com lugar, chance e custo. Liste o que foi descartado e por quê.
6. Entregue: o que faz, o fato único (provado ou NÃO provado), riscos, descartados, o que fazer antes de juntar. Com o fato NÃO provado, a mudança não está segura: diga isso primeiro.

## Autoconferência

- [ ] O fato único está nomeado e provado no degrau 4 ou 5.
- [ ] `codigo.impacto` e `codigo.ligacoes` foram usados como ponto de partida.
- [ ] Lugares fora do alcance da busca de texto foram conferidos.
- [ ] Cada risco tem lugar, chance e custo.
- [ ] A entrega diz o que fazer antes de juntar.
