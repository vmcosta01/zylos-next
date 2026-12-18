---
name: coordenar-subagentes
version: "1.0.0"
author: zylos
origem: lições do mattpocock/skills e do gstack (F54.17, análise de 2026-12-11)
license: MIT
description: Regras para o agente pai que entrevista, delega e passa o bastão a subagentes.
metadata:
  zylos:
    tags: [subagentes, delegacao, handoff, entrevista, verificacao]
    related_skills: [handoff-author, isolated-audit, professional-loop]
---
# Coordenar subagentes

## When to Use
Quando o agente vai delegar trabalho com `agente.delegar`, entrevistar a pessoa antes de um
plano ou passar o trabalho para outra sessão.

## Regras
1. **Regras chegam à filha.** A filha começa lendo o `worker.md` do projeto (`.zylos/worker.md`,
   `worker.md` ou `WORKER.md`); o zylos já põe o texto no começo da tarefa dela. Regra que só
   vale por comando ou por conversa precisa estar nesse arquivo para chegar ao subagente.
2. **Veredito de quem não escreveu.** "Pronto", "aprovado" ou "passou" sobre um trabalho é dito
   por outro agente (verificador, juiz ou revisor de outro modelo), nunca por quem o fez. O relato
   de quem fez é dado, não veredito.
3. **Entrevista só termina com os fatos conferidos.** Cada fato que a pessoa deu e que o plano usa
   (nome de arquivo, número, regra) é conferido no código ou nos dados antes de encerrar a
   entrevista. Fato não conferido fica marcado como "a conferir".
4. **Sem perguntas enquanto subagentes exploram.** Espere as filhas terminarem a exploração e
   junte o que acharam antes de perguntar algo à pessoa: a resposta pode já estar lá.
5. **Passagem de bastão com data e hora.** O texto de passagem começa com data e hora (UTC) e manda
   quem recebe conferir branches e PRs abertos antes de agir, porque o estado pode ter mudado.
6. **Delegue até a depuração.** O pai guarda o contexto para coordenar: ler logs longos, reproduzir
   e depurar um erro vai para uma filha, que devolve só a causa e a prova.

## Pitfalls
- Filha que "aprova" o próprio trabalho: peça o veredito a outro agente.
- Passagem sem hora: quem recebe age sobre um estado velho.

## Conferir antes de entregar
- [ ] A tarefa de cada filha começou com o `worker.md` do projeto.
- [ ] O veredito final veio de quem não escreveu o trabalho.
- [ ] Todo fato da entrevista usado no plano foi conferido.
- [ ] A passagem de bastão tem data e hora e manda conferir branches e PRs.
