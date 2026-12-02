---
name: refatorar-seguro
description: Refatora em passos pequenos sem mudar o comportamento
---
# Refatorar sem quebrar

1. Rode os testes antes de começar. Se algo não tem teste, escreva um que prenda o
   comportamento atual.
2. Um passo por vez (renomear, extrair função, mover arquivo), com os testes depois de cada
   passo.
3. Não misture refatoração com mudança de comportamento no mesmo commit.
4. Use `arquivos.editar_varios` para renomear em vários arquivos de uma vez (tudo ou nada).
5. No fim, o diff só pode mudar a forma, nunca o resultado.
