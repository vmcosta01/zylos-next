# Auditoria isolada da F20 "Daemon real: serviço do sistema"

| Campo | Valor |
|---|---|
| Data | 2027-01-01 |
| Auditor | Fable 5.2 pela GhostCLI, uma conversa nova por item, sem histórico de quem escreveu |
| Código lido | master `8de42c5f` (lote 83) |
| Escopo | Tarefas 20.1 a 20.7: linhas do TRACKRECORD (como alegação) e trechos dos arquivos que elas citam |
| Conferência | Cada achado foi conferido depois no código pelo Opus 5.6 |
| Limites | O auditor só viu trechos dos arquivos, sem o corpo dos testes. Por isso quase tudo voltou "refutado em parte", e boa parte é "não veio o arquivo tal". O veredito que vale é o da coluna "Final" |

## 1. Veredito por tarefa

"Final" é o resultado depois da conferência. NÃO-REFUTADO quer dizer que nada do que foi levantado se confirmou, e não que está provado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 20.1 | REFUTADO EM PARTE | NÃO-REFUTADO | São 5 reinícios em 10 minutos, e a queda seguinte desiste, como no teste `reinicia_quando_cai_e_respeita_o_limite` |
| 20.2 | REFUTADO EM PARTE | NÃO-REFUTADO | A senha é pedida fora deste arquivo (no `main.rs`), e quem a guarda é o Windows, não um texto no registro |
| 20.3 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Ver achado 1 |
| 20.4 | REFUTADO EM PARTE | NÃO-REFUTADO | O arquivo gira uma vez por dia, então 14 arquivos são 14 dias |
| 20.5 | NÃO-REFUTADO | NÃO-REFUTADO | Um teste do `main.rs` confere que `/agents` e `/soar/events` não respondem mais |
| 20.6 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Ver achado 2 |
| 20.7 | NÃO-REFUTADO | NÃO-REFUTADO | Nada levantado |

## 2. Comandos rodados

Nenhum. O aceite do 20.2 já tinha sido rodado no Windows do CI, no lote 78 (#664).

## 3. Achados

1. **Baixa. 20.3, só pela leitura.** No Linux, se a variável `USER` não existir, o comando que deixa o serviço rodar sem ninguém logado recebe o texto `$USER` e falha. Sai um aviso, e o serviço fica instalado.
2. **Baixa. 20.6, só pela leitura.** Depois que o daemon desiste por excesso de quedas, um programa novo na pasta de atualização só é visto quando o daemon é ligado de novo.

## 4. Becos

- 20.2: desligar pelo painel de serviços do Windows encerra limpo.

## 5. Situação

Nenhum achado grave. O item 20.2, que só esperava esta auditoria, passa.

Veredito: APROVADO COM RESSALVAS.
