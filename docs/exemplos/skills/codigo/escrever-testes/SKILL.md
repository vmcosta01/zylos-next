---
name: escrever-testes
description: Escreve testes para uma função ou um bug antes de mudar o código
---
# Escrever testes

1. Leia a função e os testes que já existem (`codigo.mapa` acha onde estão).
2. Escreva primeiro o teste que mostra o comportamento pedido (ou o bug). Rode e confirme
   que ele falha pelo motivo certo.
3. Cubra o caso comum, um caso de borda (lista vazia, zero, texto vazio) e um caso de erro.
4. Use os nomes e o estilo dos testes do repositório (mesma pasta, mesmo framework).
5. Só então mude o código, até o teste passar. Rode a suíte inteira no fim.
