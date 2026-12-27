---
name: metodo-entrevistar-desenho
version: "1.0.0"
author: zylos
origem: mattpocock — grill-me e grilling (MIT; F34.9)
license: MIT
description: "Faz à pessoa as perguntas que faltam decidir num plano ou desenho antes de construir, com uma resposta recomendada em cada uma."
metadata:
  zylos:
    tags: [metodo, entrevista, desenho, decisoes]
    related_skills: [metodo-principios, metodo-raio-de-impacto, metodo-registro-decisoes]
---

# Entrevistar desenho

Use antes de construir um plano, desenho ou mudança que ainda não foi decidido. Não use para tarefa que se repete e já tem padrão: use a entrevista de tarefa (`skills.da_entrevista`). Não use para fato que se descobre em arquivo ou código.

## Regras

- Fato se descobre, nunca se pergunta. Decisão se pergunta, nunca se assume.
- Pergunte só decisões que já podem ser tomadas e são independentes entre si.
- No máximo 5 perguntas por rodada, numeradas.
- Cada pergunta tem resposta recomendada, escrita para que "sim" aceite a recomendação. Um "sim" sozinho aceita todas as da rodada.
- Não construa antes do sim final.

## Procedimento

1. Monte a árvore de decisões. Cada decisão ramifica em decisões que dependem dela.
2. Descubra os fatos antes de perguntar. Use `arquivos.ler`, `codigo.ligacoes` e `codigo.impacto` para buscar em arquivos e código. Se a busca for longa, abra uma filha com `agente.delegar` e espere a resposta antes de perguntar o que depende dela.
3. Liste a fronteira: decisões cujos pré-requisitos já foram resolvidos e que são independentes entre si.
4. Pergunte toda a fronteira de uma vez, numerada, no máximo 5 por rodada. Formato:

   ❓ **Q1** - **título**: corpo da pergunta
   ➡️ resposta recomendada

5. Escreva cada pergunta em linguagem simples. Diga o que muda para a pessoa em cada opção. Não use termo técnico sem explicar.
6. Com as respostas, resolva a rodada e monte a próxima fronteira. Repita até a fronteira ficar vazia.
7. Quando não houver decisão aberta, resuma o entendimento em poucas linhas e peça o sim.
8. Só construa depois do sim. Se a pessoa corrigir o resumo, volte ao passo 2 com a correção.

## Quando não dá certo

- Se uma pergunta depende de outra ainda aberta, não a inclua na rodada. Resolva a dependência primeiro.
- Se a pessoa não souber responder, descubra o fato antes de insistir. Se for decisão, ofereça a recomendação e pergunte se aceita.
- Se a fronteira passar de 5, divida em rodadas. Não junte decisões dependentes na mesma rodada.

## Autoconferência

- [ ] A árvore de decisões foi montada e cada ramo foi resolvido ou perguntado.
- [ ] Nenhum fato foi perguntado à pessoa; todos foram buscados em arquivos ou código.
- [ ] Cada rodada teve no máximo 5 perguntas, numeradas, independentes entre si.
- [ ] Cada pergunta tinha resposta recomendada e "sim" aceitava a recomendação.
- [ ] O entendimento foi resumido e a construção só começou depois do sim.
