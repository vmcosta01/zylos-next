# Auditoria isolada da F82 "Peça certa, prazo certo, caso testado"

| Campo | Valor |
|---|---|
| Data | 2027-01-01 |
| Auditor | Fable 5.2 pela GhostCLI, uma conversa nova por item, sem histórico de quem escreveu |
| Código lido | master `aed44e66` (lote 85) |
| Escopo | Tarefas 82.1 a 82.10, menos a 82.5, medida e deixada de fora: linhas do TRACKRECORD (como alegação) e os arquivos que elas citam |
| Conferência | Cada achado foi conferido depois no código pelo Opus 5.6 |
| Limites | O auditor viu os arquivos principais, com os nomes dos testes e sem o corpo deles. O veredito que vale é o da coluna "Final" |

## 1. Veredito por tarefa

"Final" é o resultado depois da conferência. NÃO-REFUTADO quer dizer que nada do que foi levantado se confirmou, e não que está provado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 82.1 | REFUTADO | NÃO-REFUTADO | Prazo em horas que termina em dia sem expediente vai para o dia útil seguinte (CPC, art. 224, § 1º); o arquivo de 52 intimações não tem vencimento maior que o do gabarito |
| 82.2 | REFUTADO | NÃO-REFUTADO | Título que o zylos não reconhece não passa: sai o aviso de que não dá para saber se falta valor da causa. "Contestação e reconvenção" é reconhecida |
| 82.3 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | O padrão é 3 rodadas, e o relatório mostra a conta de cada caso. Ver achado 1 |
| 82.4 | REFUTADO EM PARTE | NÃO-REFUTADO | São 45 fichas: as 37 do item e as 8 de contratos e família da F83. A conferência aponta os itens que dá para achar no texto; os de leitura ficam para quem redige |
| 82.6 | REFUTADO EM PARTE | NÃO-REFUTADO | O motivo precisa de 15 letras ou mais, e isso está escrito no código; motivo curto demais pede um de verdade |
| 82.7 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Sem o acervo de leis, a ferramenta dá erro e diz que as citações não foram conferidas. Citação inexistente sai com o aviso de não usar. Ver achado 2 |
| 82.8 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | O código confere a forma (2 a 4 caminhos, um deles negociar, esperar ou não agir). Se eles são mesmo diferentes, quem garante é o modelo; isso foi medido às cegas em 16 casos |
| 82.9 | REFUTADO EM PARTE | NÃO-REFUTADO | O próprio auditor não achou caso concreto |
| 82.10 | REFUTADO EM PARTE | NÃO-REFUTADO | O regime sai primeiro do número do processo, e número inválido é apontado. Recurso ligado a outro recurso é um caso real |

## 2. Comandos rodados

Nenhum pelo auditor nem na conferência, que foi só por leitura. A prova com modelo e consulta de verdade está no #725.

## 3. Achados

1. **Baixa. 82.3.** `--repeticoes 1` é aceito, embora o plano peça ao menos 3 por caso crítico. Um caso com reprovação e resposta sem prova cai no grupo "sem nenhuma aprovação", que não diz que houve reprovação. Aberto.
2. **Baixa. 82.7.** O sigilo no `processo` depende do campo `nivelSigilo` do DataJud. Se ele vier vazio, o processo é tratado como público. A API é a pública, e não achei caso real. Aberto.

## 4. Situação

O item 82.7, que só esperava esta auditoria, passa, com o limite escrito no #725 (3 das 10 rotinas usadas na conversa).

Veredito: APROVADO COM RESSALVAS.
