# 4 guias da Altari: o que serve para o zylos (2026-12-10)

Fonte: 4 guias em PDF do site Altari (altari.ai), enviados pelo Victor. Eram imagens; texto tirado por OCR.
Análise: GPTAstra via GhostCLI; cruzamento com o PLANO-100 conferido nos itens. Só ideias: nenhum texto dos guias é copiado.

## Resumo dos guias
1. **Fable Mode** — como copiar a disciplina de trabalho de um modelo melhor para outro: (a) "carta de aposentadoria": pedir ao modelo que escreva, em 10-16 arquivos, como ele trabalha neste projeto; (b) "governador": 3 regras fixas no arquivo de instruções (planeje antes, tente refutar a própria resposta, comece pelo resultado); (c) laço que revisa o próprio trabalho até um sinal de pronto; (d) palavras que sobem o esforço (ultrathink/ultracode).
2. **Encode Your Business** — listar todas as tarefas da empresa por departamento, dar nota 0-8 em 4 perguntas (repete? tem regra? é digital? errar é barato?), transformar as de nota 6+ em arquivos de 7 seções (propósito, gatilho, entradas, passos, saída, pronto quando, casos extremos) e soltar um departamento por vez.
3. **Build the Company Brain First** — antes de automatizar, montar o "cérebro" em markdown: entrevistar quem faz cada tarefa (8 perguntas: gatilho, apps, passos, julgamentos, exceções...), auditar o que vale automatizar por custo semanal × quanto é regra × risco, e toda correção humana vira edição no cérebro.
4. **The Agentic Backend** — vários agentes em paralelo: cada um em seu git worktree, revisão de diff antes do merge, MCP com chaves injetadas na hora, agente só faz rascunho e gancho bloqueia envio para fora, banco de dados só no fim.

## O que já está no plano (não precisa de item novo)
| Ideia | Item que cobre |
|---|---|
| Regras do governador (resultado primeiro, evidência, marcar palpite) | 42.1, 42.2, 37.2 |
| Laço até condição de pronto | 37.8 |
| Subir esforço / chamar subagentes | 37.23, 37.13 |
| Arquivo de 7 seções por tarefa | 45.1 (contrato `CONTEXT.md`), 44.9 (lint de skills) |
| Correção humana vira edição no conhecimento | 32.6, 42.13 |
| Arquivo "leia primeiro" | 37.2, 45.1 |
| Worktree por agente + diff para revisar | 32.10, 37.15, 31.8 |
| Só rascunho; gancho barra envio para fora | 14.2, 37.3, F15 |
| Questionário fixo no início do projeto | 45.14 |

## Propostas novas (F47, aprovada em 2026-12-10)
| # | Prior. | Esforço | O quê | Por quê |
|---|---|---|---|---|
| 47.1 | P1 | 3-4 d | **Entrevista de tarefa → skill**: `zylos entrevistar` / ferramenta do coordenador faz as 8 perguntas (uma por vez) sobre uma tarefa que o Victor faz e grava um contrato de 7 seções (formato 45.1) como skill revisável | Hoje skills nascem de `--help` (34.8), gravação de navegador (35.9) ou do curador (33.3); falta o caminho "a pessoa explica e vira skill" |
| 47.2 | P2 | 3-4 d | **Mapa do que automatizar**: rubrica das 4 perguntas + tempo gasto tirado do rastro e contadores (44.7); tela no cockpit ordena tarefas por ganho/risco e sugere a próxima skill | Decide onde investir com número, não palpite |
| 47.3 | P1 | ~5 d | **Divisor de lote sem conflito**: antes de rodar N tarefas em paralelo, prevê os arquivos que cada uma toca (mapa de código 38.5 + raio de impacto 38.6) e agrupa as que não se cruzam em worktrees separados | É exatamente a dor da fila de merge deste projeto (PRs em conflito) |
| 47.4 | P2 | ~2 d | **Carta de despedida do modelo**: ao trocar o modelo padrão (ex.: id da GhostCLI mudou), o zylos pede ao modelo antigo um playbook de como trabalhava naquele projeto e guarda como skills para o novo | Evita perder o "jeito" quando o modelo some |

Total ~14 dias. Nenhuma é P0.
Afirmações de marketing dos guias (economia de horas, "80%") foram ignoradas.
