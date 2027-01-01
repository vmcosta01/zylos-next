# Auditoria isolada da F60 "Especificar antes de programar"

| Campo | Valor |
|---|---|
| Data | 2027-01-01 |
| Auditor | Fable 5.2 pela GhostCLI, uma conversa nova por item, sem histórico de quem escreveu |
| Código lido | master `8de42c5f` (lote 83) |
| Escopo | Tarefas 60.1 a 60.14: linhas do TRACKRECORD (como alegação) e trechos dos arquivos que elas citam |
| Conferência | Cada achado foi conferido depois no código pelo Opus 5.6; o que dava para rodar foi repetido |
| Limites | O auditor só viu trechos dos arquivos, sem o corpo dos testes. Por isso quase tudo voltou "refutado em parte", e boa parte é "não veio o arquivo tal". O veredito que vale é o da coluna "Final" |

## 1. Veredito por tarefa

"Final" é o resultado depois da conferência. NÃO-REFUTADO quer dizer que nada do que foi levantado se confirmou, e não que está provado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 60.1 | REFUTADO EM PARTE | NÃO-REFUTADO | Sem linha de teste, a tarefa fecha pelo recibo, como está escrito em `tarefas_spec.rs` |
| 60.2 | REFUTADO EM PARTE | NÃO-REFUTADO | `esclarecer.rs` corta em 5 perguntas |
| 60.3 | REFUTADO EM PARTE | NÃO-REFUTADO | Requisito sem cenário é recusado na conferência do delta (`especificacao.rs`) |
| 60.4 | REFUTADO EM PARTE | NÃO-REFUTADO | As palavras vagas apontadas como ausentes estão na lista de `checklist_requisito.rs` |
| 60.5 | REFUTADO EM PARTE | NÃO-REFUTADO | Nada do que foi levantado se confirmou |
| 60.6 | NÃO-REFUTADO | NÃO-REFUTADO | Nada levantado |
| 60.7 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | O relatório procura o texto antigo ao pé da letra; regra sem id com menos de 20 letras não é procurada, e o limite está escrito |
| 60.8 | REFUTADO EM PARTE | NÃO-REFUTADO | O texto novo da seção entra sem o título, como está escrito em `camadas.rs` |
| 60.9 | REFUTADO EM PARTE | NÃO-REFUTADO | A versão já vista fica gravada em arquivo, e `mods instalar` confere `pode_instalar` |
| 60.10 | REFUTADO EM PARTE | REFUTADO EM PARTE | Ver achado 1 |
| 60.11 | REFUTADO EM PARTE | NÃO-REFUTADO | `fluxos_api.rs` confere as chamadas no fluxo já montado; ligação para fora do trecho é recusada |
| 60.12 | NÃO-REFUTADO | NÃO-REFUTADO | Nada levantado |
| 60.13 | NÃO-REFUTADO | NÃO-REFUTADO | Nada levantado |
| 60.14 | NÃO-REFUTADO | NÃO-REFUTADO | Nada levantado |

## 2. Comandos rodados

Nenhum pelo auditor. Na conferência, o gateway ligado a um modelo por roteiro, publicando uma skill com o registro estragado (achado 1).

## 3. Achados

1. **Média. 60.10 (defeito 296).** O plano pede que, se o registro falhar, tudo volte ao que era. Com o `skills.lock` ilegível, a execução termina em falha, mas a pasta já está com a versão nova, os arquivos de apoio da anterior sumiram e o rascunho foi apagado. A instalação de skill já voltava atrás (aceite no PC em 25/12); o que falha é publicar por cima com `skills.publicar`. A causa é a ordem em `executar_publicar`: a cópia antiga é apagada antes de gravar o registro. **Consertado no #715** (`7e88c916`) e repetido nele: com o registro estragado, a versão anterior fica inteira e o rascunho continua.

## 4. Becos

- 60.9: catálogo mais velho com assinatura boa é recusado depois do novo.
- 60.11: fluxo que chama a si mesmo por dentro de um encaixe é pego no fluxo montado.

## 5. Situação

O item 60.5, que só esperava esta auditoria, passa. O 60.10 depende do conserto do achado 1, que está no #715.

Veredito: APROVADO COM RESSALVAS, contando com o #715.
