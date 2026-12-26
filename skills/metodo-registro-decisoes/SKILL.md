---
name: metodo-registro-decisoes
version: "1.0.0"
author: zylos
origem: pstack — show-me-your-work (MIT; F34.9)
license: MIT
description: "Anota cada decisão de um trabalho longo, com o motivo e a prova, num diário que só cresce e é conferido no fim."
metadata:
  zylos:
    tags: [metodo, decisoes, diario, evidencia]
    related_skills: [metodo-principios, metodo-corrigir-defeito, metodo-refatorar, metodo-arena]
---
# Registro de decisões

## Quando usar

Use em trabalho longo, com várias decisões, ou quando outra pessoa vai auditar o que foi feito.

Não use para tarefa de uma ação só, nem para registrar cada comando executado.

## Regras

- Uma linha por decisão que alguém poderia questionar. Não registre ação mecânica.
- Nunca edite linha antiga. Decisão que mudou ganha linha nova citando a anterior.
- `evidencia` é ponteiro verificável: commit, `arquivo:linha` ou comando com código de saída. Nunca escreva "testei" ou "funciona".
- `resultado` é um destes: `ok`, `revertido`, `inconclusivo`, `aberto`.
- Texto sem TAB nem quebra de linha. Célula começando com `=`, `+`, `-` ou `@` ganha um apóstrofo na frente.
- Nada de segredo ou dado pessoal no diário.

## Passos

1. Abra `.zylos/decisoes/<tarefa>.tsv`. Se não existir, crie com o cabeçalho `ts	fase	decisao	porque	evidencia	resultado`, separado por TAB. `ts` em ISO 8601 UTC.
2. Ao decidir algo questionável, acrescente uma linha no fim do arquivo (com `printf '%s\t…\n' … >>` em `codigo.executar`, cada célula entre aspas simples; nunca reescreva o arquivo inteiro).
3. Preencha `porque` em palavras simples, não com jargão. Preencha `evidencia` com o ponteiro que prova a decisão.
4. Se a decisão mudar, acrescente linha nova citando a anterior em `evidencia`. Não apague nem altere a linha antiga.
5. No fim do trabalho, confira o diário contra o que de fato foi feito (`git.diff` e `arquivos.ler`).
6. Peça a outro agente (`agente.delegar`) que aponte evidência fraca e verificação pulada. Responda com o que ele apontou e o que mudou.

## Autoconferência

- [ ] O arquivo tem o cabeçalho exato e só cresceu por acréscimo.
- [ ] Cada linha tem `evidencia` verificável e `resultado` válido.
- [ ] Nenhuma linha antiga foi editada; mudanças geraram linha nova citando a anterior.
- [ ] Nenhum segredo ou dado pessoal aparece no diário.
- [ ] Outro agente revisou e as observações foram respondidas.
