---
name: metodo-refatorar
version: "1.0.0"
author: zylos
origem: caldoai — untangle-codebase e prune-tests (MIT; F34.9)
license: MIT
description: "Refatora: arruma a organização do código sem mudar o que ele faz, em passos pequenos e com testes, e poda teste que não guarda comportamento."
metadata:
  zylos:
    tags: [metodo, refatoracao, testes, limpeza]
    related_skills: [metodo-corrigir-defeito, metodo-raio-de-impacto, metodo-abrir-pr, metodo-bloco-provado]
---
# Método refatorar

## Quando usar

Use quando o comportamento deve ficar igual e só a forma muda: ligações escondidas, ligações desnecessárias ou sobras.
Não use para corrigir defeito, para mudar requisito ou para adicionar recurso. Defeito vai para `metodo-corrigir-defeito`.

## Regras

- Pergunte de cada par de peças: essas peças deveriam mudar juntas?
- Peças que mudam juntas terminam juntas. Peças que não mudam juntas não ficam amarradas.
- Nada depende do que muda mais do que ele mesmo.
- Não misture refatoração com correção de defeito. Um passo, um motivo.
- Teste verde antes e depois de cada passo. Se ficar vermelho, volte ao passo anterior.

## Rede de segurança

1. Rode os testes do trecho que será mexido (`testes.rodar`). Anote o resultado.
2. Se não há teste, escreva um teste do comportamento atual antes de tocar no código.
3. Se o teste novo falha no código atual, ele descreve o comportamento errado: corrija o teste até passar. Se não conseguir dizer qual é o comportamento atual, pare e pergunte.
4. Faça um commit do estado verde no seu ramo. Ele é o ponto de volta.

## Passos pequenos

1. Faça uma mudança de forma por vez.
2. Rode os testes afetados (`testes.rodar`). Só avance com tudo verde.
3. Se um teste quebrar, desfaça o passo e divida em dois menores.
4. Antes de mexer em um trecho, veja o que depende dele (`codigo.impacto`).

## Os três tipos de erro

Ligações escondidas: cópia de lógica ou de valor, leitor de global setado por outro módulo, feature fatiada por camada, ordem de chamada por convenção.
Ligações desnecessárias: caller depende de interno, código estável importa o que muda sempre, função geral tem parâmetro de um workflow só, módulo raso.
Sobras: wrapper que só repassa, ponto de extensão para coisa que nunca varia, código morto.

## Casos especiais

`if` para um valor, parâmetro para um caller específico, exceção engolida, retry ou sleep, teste desabilitado: cada um é um requisito que o desenho não previu.
Trate o caso como se os requisitos de hoje fossem conhecidos desde o início. Procure um único ajuste por trás de vários sintomas.
Se o redesenho dispensa o caso especial, remova-o. Se não dispensa, nomeie o requisito que ele guarda.

## Podar testes

Mantenha só teste que depende do comportamento pretendido. Poda em três classes:
- Depende do passado: afirma que código removido continua ausente.
- Depende de nada: testa o navegador, afirma o mock, afirma o que o tipo já garante.
- Depende da implementação: esperado derivado da mesma lógica, estado privado, ordem interna de chamada, helper invocado.

Ao podar: delete o teste, reescreva contra comportamento o que também cobre comportamento alheio, delete código de produção que só existia para os testes removidos.
Use `/podar-testes` para a poda. Use `/desembaracar` para procurar ligações escondidas no projeto todo. Use `/simplificar` só no que acabou de mudar.

## Autoconferência

- [ ] Testes verdes antes e depois de cada passo.
- [ ] Nenhum passo misturou refatoração com correção de defeito.
- [ ] Peças que mudam juntas estão juntas; as demais não estão amarradas.
- [ ] Nenhum teste restante afirma código extinto, mock ou ordem interna.
- [ ] Casos especiais removidos ou com requisito nomeado.
- [ ] Comportamento igual ao de antes, conferido por teste.
