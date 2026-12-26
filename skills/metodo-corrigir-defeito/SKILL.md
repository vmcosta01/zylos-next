---
name: metodo-corrigir-defeito
version: "1.0.0"
author: zylos
origem: pstack — playbook bug-fix (MIT; F34.9)
license: MIT
description: "Corrige um defeito com prova: reproduz o erro, acha a causa por eliminação, conserta e mostra o teste falhando antes e passando depois."
metadata:
  zylos:
    tags: [metodo, defeito, correcao, evidencia]
    related_skills: [metodo-principios, metodo-raio-de-impacto, metodo-bloco-provado]
---
# Método — Corrigir Defeito

## Quando usar

Use quando um defeito foi relatado e precisa de conserto com prova.

Não use para construir recurso novo, refatorar sem defeito ou quando o erro ainda não foi observado.

## Regras

- Sem reprodução não há conserto.
- Reproduza pela mesma superfície que a pessoa usa.
- Conserte a causa no menor lugar possível.
- Teste novo prova o defeito, não a implementação.

## Passos

1. Reproduza o erro duas vezes pela mesma superfície que a pessoa usa. Critério de parada: o erro aparece nas duas rodadas.
2. Reduza o caso até o menor que ainda falha. Critério de parada: remover qualquer parte faz o erro sumir.
3. Ache a causa por eliminação: uma hipótese por vez, cada uma com o resultado que a derrubaria. Critério de parada: uma hipótese sobrevive a todas as tentativas de derrubá-la.
4. Escreva o teste que falha pelo motivo certo; se já existe um que falha por esse defeito, use-o. Critério de parada: o teste falha antes do conserto e falha por causa do defeito.
5. Conserte a causa no menor lugar. Critério de parada: o teste passa e o comportamento volta ao esperado.
6. Rode o caso duas vezes depois do conserto. Critério de parada: as duas rodadas passam.
7. Procure o mesmo defeito em lugares irmãos. Critério de parada: cada lugar irmão foi conferido e o resultado registrado.
8. Rode o resto dos testes. Critério de parada: nenhum teste que passava antes falha agora.

## Se não der certo

Se não reproduzir, não conserte: diga o que tentou e o que falta para reproduzir.

Se o teste não falhar, a hipótese está errada: volte ao passo 3.

Se o conserto quebrar outro teste, reverta e volte ao passo 3.

## Entrega

Entregue um bloco `Evidência` com:

- Comando, código de saída e trecho da saída das quatro rodadas: duas antes e duas depois.
- A causa em uma frase.
- O teste que prova o defeito, novo ou já existente.

## Autoconferência

- [ ] Reproduzi duas vezes antes de mexer.
- [ ] O teste do defeito falhou pelo motivo certo antes do conserto.
- [ ] Rodei duas vezes depois do conserto.
- [ ] Conferi lugares irmãos e rodei o resto dos testes.
- [ ] O bloco `Evidência` tem as quatro rodadas, a causa em uma frase e o teste.
