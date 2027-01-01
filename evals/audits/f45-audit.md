# Auditoria isolada da F45 "Ideias do icm-architect: etapas com contrato e checagem"

| Campo | Valor |
|---|---|
| Data | 2027-01-01 |
| Auditor | Fable 5.2 pela GhostCLI, uma conversa nova por item, sem histórico de quem escreveu |
| Código lido | master `8de42c5f` (lote 83) |
| Escopo | Tarefas 45.1 a 45.14: linhas do TRACKRECORD (como alegação) e trechos dos arquivos que elas citam |
| Conferência | Cada achado foi conferido depois no código pelo Opus 5.6; o que dava para rodar foi repetido |
| Limites | O auditor só viu trechos dos arquivos, sem o corpo dos testes. Por isso quase tudo voltou "refutado em parte", e boa parte é "não veio o arquivo tal". O veredito que vale é o da coluna "Final" |

## 1. Veredito por tarefa

"Final" é o resultado depois da conferência. NÃO-REFUTADO quer dizer que nada do que foi levantado se confirmou, e não que está provado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 45.1 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Etapa sem entradas é válida de propósito; item vazio na lista só falha na montagem |
| 45.2 | REFUTADO EM PARTE | NÃO-REFUTADO | O caminho relativo é juntado à pasta da tarefa (`contrato.rs`), e busca e listagem passam pelo filtro do contrato |
| 45.3 | NÃO-REFUTADO | NÃO-REFUTADO | Conferência velha é recusada em `orchestrate_api.rs` |
| 45.4 | REFUTADO | NÃO-REFUTADO | A etapa seguinte lê o arquivo pelas entradas do contrato; a marca em `.zylos/saidas.sha256` existe, e a edição à mão fica |
| 45.5 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Ver achado 1 |
| 45.6 | REFUTADO EM PARTE | NÃO-REFUTADO | O trecho é procurado como pedaço contíguo: uma frase sem o "não" do original dá "não encontrada" |
| 45.7 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Ver achado 2 |
| 45.8 | REFUTADO EM PARTE | NÃO-REFUTADO | `orchestrate_api.rs` registra o aviso, e o modo de bloquear recusa na montagem |
| 45.9 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Pasta sem nota própria não ganha índice |
| 45.10 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Mesma causa do achado 1 |
| 45.11 | REFUTADO EM PARTE | NÃO-REFUTADO | Dois nomes que só mudam na caixa são recusados; mover uma pasta para dentro dela mesma foi testado na CLI, e arquivos e link ficaram certos |
| 45.12 | REFUTADO EM PARTE | NÃO-REFUTADO | Etapa é `NN-`, `output/` ou `check.md`, como está escrito |
| 45.13 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Só cópia quase idêntica é apontada, que é o limite escrito |
| 45.14 | REFUTADO EM PARTE | NÃO-REFUTADO | `questionario.rs` acusa estrutura em excesso; a pergunta única tem teste em `projeto.rs` |

## 2. Comandos rodados

Nenhum pelo auditor. Na conferência, `zylos-cli` ligada a um gateway isolado para 45.7 e 45.11.

## 3. Achados

1. **Baixa. 45.5 e 45.10 (defeito 294).** Um link com espaço, escrito `[x](<meu arquivo.md>)`, é cortado no espaço e aparece como quebrado. **Consertado no #715** e repetido nele (`7e88c916`).
2. **Baixa. 45.7 (defeito 293).** Um termo proibido com mais de 6 palavras é aceito na lista e nunca é achado, sem aviso. **Consertado no #715** e repetido nele (`7e88c916`).

## 4. Becos

- 45.2: sair da pasta com caminho relativo não passa.
- 45.6: citação com palavra tirada do meio não passa.
- 45.11: reorganizar por cima de arquivo que já existe é recusado.

## 5. Situação

Nenhum achado grave. Os dois são pequenos e têm conserto no #715. O item 45.7, que só esperava esta auditoria, passa.

Veredito: APROVADO COM RESSALVAS.
