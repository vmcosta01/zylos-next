# HANDOFF F64 — Jurídico: pedido sem barra, citações, DJEN, sigilo, autos, caso, ato, Exner e audiência

> **Situação em 2026-12-25:** 9 itens no registro: 9 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F64 tratou de itens da análise `docs/reverse-engineering/juridico-2026-12-16.md`, com detalhes no log de 2026-12-16 (F64.0 a F64.7).
Todos os itens estão 🟡: código e testes no master, falta uso real.
Os itens cobrem pedido sem barra, conferência de citações de lei, monitor do DJEN, sinal de sigilo processual, estrutura dos autos e prova da leitura, o caso como grafo, o arco do ato judicial, Exner e transcrição de audiência.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 64.0 | O gateway reconhece o comando pedido, com classificador determinístico e conservador, nota de dúvida em empate e `ZYLOS_INTENCAO=0` desliga | `apps/zylos-gateway/src/intencao.rs` |
| 64.1 | Conferência de citações de lei (`zylos-cli citacoes`): artigo e súmula contra acervo JSONL local (✅/🔴/⚠️), travas contra falso vermelho | Crate `zylos-juridico` (`verificar.rs`, `normas.rs`) |
| 64.2 | Monitor do DJEN (`zylos-cli djen`): consulta pela OAB, dedup e relatório acumulativo; erro de consulta nunca vira "sem novas" | `zylos_juridico::djen` |
| 64.3 | Sinal de sigilo processual antes de a tarefa sair da máquina: número CNJ em todas as formas e menção a segredo de justiça; o aviso não traz o trecho | `zylos_egress::sigilo` |
| 64.4 | Estrutura dos autos e prova da leitura (`zylos-cli autos`): peças e remissões, e duas leituras iguais com cruzamento com o texto do PDF | `zylos_juridico::autos` e `prova` |
| 64.5 | O caso como grafo (`zylos-cli caso`): SQLite por caso, declarações com trecho citado e contradições | `zylos_juridico::caso` |
| 64.6a | O arco do ato judicial (`zylos-cli ato`): portões do CPC, art. 489, e marcas de texto de máquina | `zylos_juridico::ato` e `voz` |
| 64.6b | Exner: do grafo de argumentos à peça em.docx (`zylos-cli exner`): nada entra na peça fora do grafo; portões mecânicos fail-closed | `zylos_juridico::exner` |
| 64.7 | Transcrição de audiência (`zylos-cli audiencia`): em volta do whisper.cpp, só no processador e só nesta máquina | `zylos_juridico::audiencia` |

## 3. Blockers Conhecidos

- 64.0: falta prova em uso real. Aceite: pedidos reais no chat. Evidência: 7 testes; mordida conferida.
- 64.1: falta prova em uso real. Aceite: conferir uma peça real. Evidência: testes do PR.
- 64.2: falta prova em uso real. Aceite: consulta real na API pública. Evidência: testes do PR.
- 64.3: falta prova em uso real. Aceite: tarefa real com processo em segredo. Evidência: testes do PR; revisão Opus e Fable.
- 64.4: falta prova em uso real. Aceite: um processo real do PJe ou eproc. Evidência: testes do PR.
- 64.5: falta prova em uso real. Aceite: montar um caso real. Evidência: testes do PR.
- 64.6a: falta prova em uso real. Aceite: um ato real. Evidência: testes do PR (3 de `voz`).
- 64.6b: falta prova em uso real. Aceite: gerar uma peça real. Evidência: testes do PR.
- 64.7: falta prova em uso real. Aceite: transcrever uma audiência real no PC. Evidência: testes do PR.

## 4. Próximo Passo Esperado

1. Rodar pedidos reais no chat para o item 64.0.
2. Conferir uma peça real para o item 64.1.
3. Fazer uma consulta real na API pública para o item 64.2.
4. Rodar uma tarefa real com processo em segredo para o item 64.3.
5. Usar um processo real do PJe ou eproc para o item 64.4.
6. Montar um caso real para o item 64.5.
7. Usar um ato real para o item 64.6a.
8. Gerar uma peça real para o item 64.6b.
9. Transcrever uma audiência real no PC para o item 64.7.

## 5. Perguntas Abertas

Nenhuma no registro.
