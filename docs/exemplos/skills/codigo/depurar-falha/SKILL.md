---
name: depurar-falha
description: Acha a causa de um teste que falha ou de um erro antes de corrigir
---
# Depurar uma falha

1. Leia a mensagem inteira: arquivo, linha e valores esperado e obtido.
2. Reproduza com o menor comando possível (`filtro` do `testes.rodar` com o nome do teste).
3. Forme uma hipótese e confira lendo o código, não chutando mudanças.
4. Corrija a causa, não o sintoma (nada de mudar o teste para passar).
5. Rode o teste da falha e depois a suíte inteira.
