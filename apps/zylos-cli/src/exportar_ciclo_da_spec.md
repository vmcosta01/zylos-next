---
name: ciclo-da-spec
description: Antes de programar uma mudança, siga o ciclo da especificação do zylos (zylos spec) — perguntar, conferir, aprovar, planejar, programar com prova.
---

# Ciclo da especificação

Use quando for mudar o comportamento do sistema. Cada passo é um comando `zylos spec`.

1. `zylos spec nova <nome>`: cria `mudancas/<nome>/` com a proposta e as especificações.
2. `zylos spec esclarecer <nome>`: responde as dúvidas da proposta (no máximo 3 por vez).
   Dúvida de escopo ou de segurança nunca se adivinha: pergunte à pessoa.
3. `zylos spec checklist <nome>`: confere se cada requisito é obrigatório, mensurável,
   trata erro e não é ambíguo. Resolva ou aceite cada item com uma linha `Aceito:`.
4. `zylos spec validar <nome>` e depois `zylos spec aprovar <nome>`.
5. `zylos spec tarefas <nome>`: gera a lista de tarefas; `[P]` pode correr em paralelo.
6. `zylos spec analisar <nome>`: procura requisito sem tarefa e choque com as regras.
7. Programe. Uma tarefa só está feita com teste que passou ou com um RECIBO.
8. `zylos spec conferir <nome>` e, no fim, `zylos spec arquivar <nome>`.

Se um comando não existir na sua versão do zylos, pule o passo e diga isso à pessoa.
