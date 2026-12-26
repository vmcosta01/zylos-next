# HANDOFF F42 — Jeito de trabalhar dos projetos do Claude no zylos

> **Situação em 2026-12-25:** 17 itens no registro: 13 concluídos ✅, 4 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F42 foi aprovada pela pessoa dona do sistema em 2026-12-08, com 17 itens. O objetivo é definir o jeito de trabalhar dos projetos do Claude dentro do zylos, complementando a estrutura já trazida pela F31, que inclui coordenador, conversas, cartões, checklist, lembretes e memória por assunto.
O plano aponta que o coordenador recebia apenas cinco regras curtas e as conversas não recebiam regras de trabalho. Também faltavam reações, anexos, mensagem corrigida, prioridade entre conversas e revisão por outro modelo. A comparação item por item está em `docs/reverse-engineering/conversas-claude-2026-12-08.md`.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 42.1 | Bloco comum de regras de trabalho usado pelo coordenador e por `pedido_da_conversa` | PRs #207, #508 |
| 42.2 | Pedido vale inteiro, dúvida resolvida pela leitura mais provável, afirmação com evidência | PRs #207, #517 |
| 42.3 | Rótulo de origem em cada mensagem; nada de fora conta como aprovação | PRs #207, #508 |
| 42.4 | Reações com emoji no chat dos projetos, com "recebi" automático retirado quando a resposta sai | PRs #207, #508 |
| 42.5 | Revisão por outro modelo depois de cada conversa de código | PR #207 |
| 42.6 | Coordenador resume em uma frase o que cada conversa entregou | PRs #207, #531 |
| 42.7 | Anexos na mensagem e biblioteca do projeto | PRs #207, #508 |
| 42.8 | Corrigir a própria mensagem com linha final "Editado:..." | PRs #207, #508 |
| 42.9 | Prioridade nos recados entre conversas: agora, próxima, depois | PRs #207, #508 |
| 42.10 | Levar uma conversa para outra máquina | PRs #207, #508 |
| 42.11 | Subagente que herda o contexto em `agente.delegar` | PRs #207, #508 |
| 42.12 | Disciplina de testes: repetir só o que falhou, perguntar na 5ª repetição | PRs #207, #517 |
| 42.13 | Memória gravada pela conversa na hora e lembranças marcadas com a idade | PR #207 |
| 42.14 | Artefatos publicados pelo gateway, com comentários respondidos pela conversa | PRs #207, #517, #531 |
| 42.15 | Lista de conversas com filtro por estado e concluídas escondidas | PRs #207, #508 |
| 42.16 | Horários no fuso da pessoa | PRs #207, #508 |
| 42.17 | Lições da construção para o próprio zylos | PR #207 |

## 3. Blockers Conhecidos

- 42.2: código pronto, falta prova em uso real; revisão por outro modelo via GhostCLI; falta execução real.
- 42.6: parcial no registro — o código posta só a primeira linha da revisão; falta o resumo de uma frase por conversa entregue, achado da conferência de 2026-12-09. Aceite no PC em 2026-12-24 (#531): em dois projetos, uma frase certa sobre o que cada conversa entregou.
- 42.12: código pronto, falta prova em uso real; revisão por outro modelo via GhostCLI; falta execução real.
- 42.13: código pronto, falta prova em uso real; revisão por outro modelo via GhostCLI; falta execução real.
- 42.17: código pronto, falta prova em uso real; revisão por outro modelo via GhostCLI; falta execução real.

## 4. Próximo Passo Esperado

1. Executar os itens 🟡 em uso real: 42.2, 42.12, 42.13 e 42.17, com revisão por outro modelo via GhostCLI.
2. Confirmar em uso real o resumo de uma frase por conversa entregue do item 42.6, além do aceite já registrado em 2026-12-24 (#531).
3. Registrar a evidência de execução real de cada item 🟡 no TRACKRECORD, mantendo o estado ✅ apenas quando houver prova.

## 5. Perguntas Abertas

Nenhuma no registro.
