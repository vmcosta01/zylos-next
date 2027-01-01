# Auditoria isolada da F38 "Lições da rodada de repositórios de 2026-12-03"

| Campo | Valor |
|---|---|
| Data | 2027-01-01 |
| Auditor | Fable 5.2 pela GhostCLI, uma conversa nova por item, sem histórico de quem escreveu |
| Código lido | master `8de42c5f` (lote 83) |
| Escopo | Tarefas 38.1 a 38.10: linhas do TRACKRECORD (como alegação) e trechos dos arquivos que elas citam |
| Conferência | Cada achado foi conferido depois no código pelo Opus 5.6 |
| Limites | O auditor só viu trechos dos arquivos, sem o corpo dos testes. Por isso quase tudo voltou "refutado em parte", e boa parte é "não veio o arquivo tal". O veredito que vale é o da coluna "Final" |

## 1. Veredito por tarefa

"Final" é o resultado depois da conferência. NÃO-REFUTADO quer dizer que nada do que foi levantado se confirmou, e não que está provado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 38.1 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Ver achado 1 |
| 38.2 | REFUTADO EM PARTE | NÃO-REFUTADO | O token é conferido de novo a cada 5 segundos nas conexões abertas; vencido ou de aparelho revogado não passa |
| 38.3 | NÃO-REFUTADO | NÃO-REFUTADO | Nada levantado |
| 38.4 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Ver achado 2 |
| 38.5 | REFUTADO EM PARTE | NÃO-REFUTADO | Medido contra o rust-analyzer em 12 sorteios de 30 funções, acima da meta |
| 38.6 | REFUTADO EM PARTE | NÃO-REFUTADO | Medido em 11 commits antigos, 11 de 11 arquivos |
| 38.7 | NÃO-REFUTADO | NÃO-REFUTADO | Nada levantado |
| 38.8 | REFUTADO EM PARTE | NÃO-REFUTADO | A chave é o conteúdo do pedido: entrada diferente nunca lê resposta guardada de outra |
| 38.9 | REFUTADO EM PARTE | NÃO-REFUTADO | O laço do agente termina em "falhou" quando a entrega não aparece |
| 38.10 | REFUTADO EM PARTE | NÃO-REFUTADO | O pedido grande muda a execução para o modo plano, que só edita depois da aprovação; "teste rápido" é a exceção escrita no plano |

## 2. Comandos rodados

Nenhum.

## 3. Achados

1. **Baixa. 38.1, só pela leitura.** A conferência aceita como definição uma linha que seja só `Nome,`, para alcançar variantes de enum. Um tipo que não existe mais passa se sobrar uma linha assim em outro lugar.
2. **Baixa. 38.4.** Campos como os argumentos de uma ferramenta saem inteiros para o celular. Está escrito no cabeçalho do arquivo como escolha.

## 4. Becos

- 38.3: um aparelho só de leitura não passa em nenhuma rota que muda algo.

## 5. Situação

Nenhum achado grave. O item 38.7, que só esperava esta auditoria, passa.

Veredito: APROVADO COM RESSALVAS.
