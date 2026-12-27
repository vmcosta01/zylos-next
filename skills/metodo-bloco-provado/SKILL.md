---
name: metodo-bloco-provado
version: "1.0.0"
author: zylos
origem: 100x — verificação formal por bloco (MIT; F34.9)
license: MIT
description: "Prova que uma parte em que errar custa caro (prazo, dinheiro, permissão) está certa, com regras que podem falhar e um defeito plantado."
metadata:
  zylos:
    tags: [metodo, verificacao, propriedades, bloco]
    related_skills: [metodo-principios, metodo-raio-de-impacto, metodo-corrigir-defeito]
---

# Bloco provado

Use na parte do sistema em que errar custa caro: dinheiro, prazo, permissão ou dado que se perde. Não use em código descartável, texto ou parte sem regra que possa quebrar. Não use quando não houver regra que possa ser escrita como frase falsa.

## Regras

- Escreva as seis propriedades antes de provar qualquer uma.
- Cada propriedade é uma frase que pode ser falsa.
- Achado não se resolve enfraquecendo a propriedade. Se a propriedade quebrou, o código está errado ou a propriedade está errada: corrija um dos dois e registre por quê.
- Chame o código real, não uma cópia.
- Guarde a saída vermelha do defeito plantado.

## Procedimento

1. Escolha um bloco pequeno e bem definido. Se o bloco for grande demais, divida até cada parte ter regra própria.
2. Escreva as seis propriedades em frases que podem ser falsas: estado, transições, pré-condições, pós-condições, invariantes e progresso. Se uma não existe no bloco, escreva "não se aplica" e o motivo; não invente.
3. Escolha a ferramenta mais barata que serve:
   - Todos os casos, quando o domínio é pequeno.
   - Testes por propriedade com casos sorteados e semente fixa, quando o domínio é grande.
   - Provador formal, só se já existir no projeto.
4. Prove cada propriedade chamando o código real. Não prove contra uma cópia do código.
5. Só para testar a própria verificação, plante um defeito numa cópia descartável do projeto, nunca no código de verdade. Rode a verificação e guarde a saída vermelha.
6. Confira as costuras: a pós-condição de um bloco tem de atender à pré-condição do seguinte. Se não atender, registre a costura quebrada.
7. Entregue a tabela: propriedade, como foi provada, saída vermelha do defeito plantado, situação (vale, quebrada ou não provada).

## Quando não dá certo

- Se o domínio for grande demais para todos os casos, use testes por propriedade com semente fixa e registre a semente.
- Se não houver provador no projeto, não instale um só para esta verificação. Use testes por propriedade.
- Se o defeito plantado não virar vermelho, confira se ele muda mesmo o comportamento. Se muda, a propriedade não está testando nada: reescreva a propriedade e repita o passo 5.
- Se a costura quebrar, prove o bloco seguinte com a garantia real do anterior, não com a garantia esperada.

## Autoconferência

- [ ] O bloco escolhido é pequeno e bem definido.
- [ ] As seis propriedades foram escritas antes de qualquer prova.
- [ ] Cada propriedade foi provada chamando o código real.
- [ ] O defeito plantado virou vermelho e a saída foi guardada.
- [ ] As costuras entre blocos foram conferidas.
- [ ] A tabela de entrega tem propriedade, como foi provada, saída vermelha e situação.
