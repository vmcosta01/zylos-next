# Auditoria isolada da F56 "Ideias da rodada de 40 repositórios"

| Campo | Valor |
|---|---|
| Data | 2026-12-29 |
| Auditor | Fable 5.2 pela GhostCLI, uma conversa nova por item, sem histórico de quem escreveu |
| Código lido | master `8b80f9f0` (lote 78) |
| Escopo | Tarefas 56.1 a 56.17: linhas do TRACKRECORD (como alegação) e trechos dos arquivos que elas citam |
| Conferência | Cada achado foi conferido depois no código pelo Opus 5.6; os confirmados que mudam o resultado foram repetidos com teste no `0e9413ce` (PR 660) |
| Limites | O auditor só viu trechos dos arquivos, sem o corpo dos testes. Por isso respondeu "refutado em parte" em todos os itens, e boa parte do que levantou é "não veio o arquivo tal". O veredito que vale é o da coluna "Final" |

## 1. Veredito por tarefa

"Final" é o resultado depois da conferência. NÃO-REFUTADO quer dizer que nada do que foi levantado se confirmou, e não que está provado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 56.1 | REFUTADO EM PARTE | REFUTADO EM PARTE | `rotina_mod.rs::nome_do_mod`; ver achado 2 |
| 56.2 | REFUTADO EM PARTE | NÃO-REFUTADO | Nada do que foi levantado se confirmou |
| 56.3 | REFUTADO EM PARTE | NÃO-REFUTADO | Memória sem validade não vence, que é o combinado |
| 56.4 | REFUTADO EM PARTE | NÃO-REFUTADO | As dobras são validadas inteiras antes de valer |
| 56.5 | REFUTADO EM PARTE | NÃO-REFUTADO | O limite de arquivos vale para a frase mostrada, não para a conferência |
| 56.6 | REFUTADO EM PARTE | NÃO-REFUTADO | Prefixo de SHA é aceito de propósito |
| 56.7 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Ver achado 5 |
| 56.8 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Ver achado 5 |
| 56.9 | REFUTADO EM PARTE | REFUTADO EM PARTE | `rodizio.rs::marcar_limite`; ver achado 1 |
| 56.10 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | O liberador é ligado em `canais_api.rs`; ver achado 5 |
| 56.11 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Ver achado 4 |
| 56.12 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | O cliente tem resolvedor próprio, que confere o endereço de novo; ver achado 3 |
| 56.13 | REFUTADO EM PARTE | NÃO-REFUTADO | Os dois modos rodaram nas mesmas tarefas e o relatório traz custo e acerto |
| 56.14 | REFUTADO EM PARTE | NÃO-REFUTADO | `testar=nao` é escolha de quem salva |
| 56.15 | REFUTADO EM PARTE | NÃO-REFUTADO | Nada do que foi levantado se confirmou |
| 56.16 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Ver achado 5 |
| 56.17 | REFUTADO EM PARTE | NÃO-REFUTADO | Nada do que foi levantado se confirmou |

## 2. Comandos rodados

Nenhum pelo auditor. Na conferência, o gateway ligado a um provedor de mentira que recusa por excesso (achado 1) e um teste de unidade (achado 2).

## 3. Achados

1. **Alta. 56.9 (defeito 273).** Se o provedor recusa por excesso e manda esperar zero (`Retry-After: 0`), a chave não fica de castigo e o rodízio devolve a mesma, sem contar tentativa. Medido: 220 pedidos em 10 segundos na primeira chave e nenhum na segunda. Com espera de 5 segundos, foram 4 pedidos, dois em cada chave. **Consertado no #660** e repetido no `0660a832`: 2 pedidos, um em cada chave.
2. **Média. 56.1 (defeito 276).** O nome do mod é cortado em 40 letras. Duas rotinas com o mesmo começo dão a mesma pasta, e a segunda grava por cima da primeira sem aviso. **Consertado no #660** e repetido no `0660a832`: são dois mods.
3. **Baixa. 56.12 (defeito 277), só pela leitura.** O proxy de saída limita o corpo do pedido, mas lê a resposta inteira na memória. **Consertado no #660**, com teto e teste próprio.
4. **Baixa. 56.11, só pela leitura.** O item cita Claude Code, Codex e Cursor; há leitor para os dois primeiros e nenhum para o Cursor.
5. **Baixa, só pela leitura.** 56.7: a conferência não olha o que a especificação manda remover e acha o teste pelo nome. 56.8: numa corrida entre duas mudanças, o aviso diz "você fixou" sem ter sido a pessoa. 56.10: a resposta mostra o tamanho da fila a qualquer dono de login. 56.16: a lista grande só é notada no primeiro nível do resultado.

## 4. Becos

- 56.1: dois conectores com o mesmo nome são recusados na leitura da pasta.
- 56.12: trocar o DNS no meio do caminho não passa, pelo resolvedor próprio.
- 56.15: pacote que depende de si mesmo não é caso de regra.

## 5. Situação

Os achados 1 a 3 foram consertados no #660. Os achados 4 e 5 são baixos e ficam registrados como limites. O item 56.13, que só esperava esta auditoria, passa.

Veredito: APROVADO COM RESSALVAS.
