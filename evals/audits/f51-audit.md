# Auditoria isolada da F51 "Skills seguras e PRs de agente auditáveis"

| Campo | Valor |
|---|---|
| Data | 2027-01-01 |
| Auditor | Fable 5.2 pela GhostCLI, uma conversa nova por item, sem histórico de quem escreveu |
| Código lido | master `aed44e66` (lote 85) |
| Escopo | Tarefas 51.1 a 51.7: linhas do TRACKRECORD (como alegação) e os arquivos que elas citam |
| Conferência | Cada achado foi conferido depois no código pelo Opus 5.6; o do 51.2 foi repetido com um teste |
| Limites | O auditor viu os arquivos principais, com os nomes dos testes e sem o corpo deles. O veredito que vale é o da coluna "Final" |

## 1. Veredito por tarefa

"Final" é o resultado depois da conferência. NÃO-REFUTADO quer dizer que nada do que foi levantado se confirmou, e não que está provado.

| Tarefa | Auditor | Final | Evidência |
|---|---|---|---|
| 51.1 | NÃO-REFUTADO | NÃO-REFUTADO | O auditor tentou nomes de teste, `sed -i`, `tee` e `#[cfg(test)]` com assert, e a trava pegou todos |
| 51.2 | REFUTADO EM PARTE | REFUTADO EM PARTE | Ver achado 1. Os outros dois casos não se confirmam: ordem que cita o script sem a extensão vira "Revisar", que já pede aprovação; e mais de 200 arquivos viram "script não lido" |
| 51.3 | NÃO-REFUTADO | NÃO-REFUTADO | A skill entra com "não verificada" gravada, e a prévia passa pela varredura antes de instalar |
| 51.4 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | Skill em 3 níveis de pasta não é achada por `pastas_de_skill`. Skill sem assinatura não vira "Assinada": `entrada` exige o arquivo. Ver achado 2 |
| 51.5 | REFUTADO EM PARTE | NÃO-REFUTADO | A impressão cobre a pasta inteira da skill, que é tudo o que se copia; se mudar algo entre a prévia e a instalação, ela é recusada. Skill que traz ganchos ou permissões no cabeçalho é bloqueada |
| 51.6 | REFUTADO EM PARTE | NÃO-REFUTADO | O bloco é gerado em quatro lugares: `ciclo.rs`, `prs.rs`, `promocao_nucleo.rs` e `evolucao_api.rs`. Comparar a fila com o maior tempo do histórico é a regra escrita. Provado no PC com um PR aberto pelo zylos (#725) |
| 51.7 | REFUTADO EM PARTE | NÃO-REFUTADO, com ressalva | AGPL, GPL, LGPL e outras pedem confirmação. Ver achado 3 |

## 2. Comandos rodados

Nenhum pelo auditor. Na conferência, `cargo test -p zylos-ferramentas --lib skills`: sem o conserto do achado 1, os testes novos falham; com ele, os 69 passam.

## 3. Achados

1. **Alta. 51.2.** A varredura lia 4 níveis de pasta, e a cópia copia todos. Uma skill de fora com um script em pasta mais funda saía "Liberado", sem script na lista, e era copiada sem pedir aprovação. Repetido com teste. Na mesma função, arquivo sem extensão grande demais era pulado em silêncio. Conserto escrito, testado e aprovado com ressalvas pelo Fable 5.2; a ressalva que dava para fechar (script com outra extensão) entrou com mais um teste. Ainda fora do master.
2. **Baixa. 51.4.** `conferir` compara só a impressão. Trocar à mão a origem de uma skill no `skills.lock` não é apontado. Aberto.
3. **Baixa. 51.7.** A MPL-2.0, que obriga só a abrir os arquivos mudados, não está na lista e passa sem aviso. Aberto.

## 4. Situação

O item 51.6, que só esperava esta auditoria, passa. O 51.2 depende de o conserto do achado 1 entrar.

Veredito: APROVADO COM RESSALVAS.
