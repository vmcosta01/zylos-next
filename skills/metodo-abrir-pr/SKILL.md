---
name: metodo-abrir-pr
version: "1.0.0"
author: zylos
origem: caldoai — untangle-codebase e prune-tests (MIT; F34.9)
license: MIT
description: "Prepara e abre um PR fácil de conferir ao terminar um bloco de trabalho: uma ideia, diff relido, revisão de outra pessoa e acompanhamento até entrar."
metadata:
  zylos:
    tags: [metodo, pull-request, revisao, entrega]
    related_skills: [metodo-refatorar, metodo-corrigir-defeito, metodo-raio-de-impacto, metodo-bloco-provado]
---
# Método abrir PR

## Quando usar

Use ao terminar um bloco de trabalho e abrir um PR para outra pessoa conferir.
Não use para trabalho que ainda não passou nos testes, nem para empilhar várias ideias em um só PR.

## Regras

- Uma ideia por PR.
- Quem aprova e junta é a pessoa ou a fila do projeto, nunca o autor.
- Nunca desliga um teste para ficar verde. Teste vermelho é problema, não ruído.
- CI vermelho se lê no log antes de rodar de novo.

## Preparar

1. Rode os testes do bloco (`testes.rodar`). Anote comando e resultado.
2. Leia o diff inteiro (`git.diff`), do começo ao fim, sem pular trecho.
3. Procure no diff: sobra, segredo, caminho pessoal, mudança que ninguém pediu.
4. Remova o que achou. Rode os testes de novo.
5. Simplifique só o que acabou de mudar (`/simplificar`). Não reescreva o projeto todo.
6. Se o diff cresceu além de uma ideia, divida em dois PRs e repita os passos 1 a 5 em cada um.

## Revisão

1. Peça revisão a quem não escreveu o código (`agente.delegar` ou pessoa).
2. A revisão procura: comportamento novo sem teste, caminho quebrado, segredo, sobra.
3. Responda cada comentário com mudança ou com motivo. Não feche comentário sem um dos dois.
4. Se a revisão achar defeito, corrija e releia o diff inteiro de novo.

## Descrição

Escreva três partes:
- O que muda para quem usa.
- Como foi provado: comandos rodados e resultado de cada um.
- O que NÃO foi provado: caminho, ambiente ou caso deixado de fora.

## Acompanhar até entrar

1. Abra o PR (`github.abrir_pr`).
2. Acompanhe o CI. Se ficar vermelho, leia o log antes de rodar de novo.
3. Corrija a causa, não o sintoma. Não desligue teste, não mude o esperado sem motivo.
4. Releia o diff final. Só então entregue para aprovação.
5. Pare quando a pessoa ou a fila aprovar e juntar. Não junte você mesmo.

## Autoconferência

- [ ] Uma ideia só no PR.
- [ ] Diff inteiro relido, sem sobra, segredo, caminho pessoal ou mudança não pedida.
- [ ] Simplificação aplicada só ao que mudou.
- [ ] Revisão de quem não escreveu, com cada comentário respondido.
- [ ] Descrição com o que muda, como foi provado e o que não foi provado.
- [ ] CI verde por causa corrigida, sem teste desligado.
- [ ] Aprovação e junção feitas por quem não é o autor.
