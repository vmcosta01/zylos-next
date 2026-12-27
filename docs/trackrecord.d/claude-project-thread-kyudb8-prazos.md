### 2026-12-27 — F91.3 a F91.5: publicação sem a OAB, republicação e data mais segura

- 91.3 🟡 O painel do dia consulta o DJEN pela OAB e também pelo número de cada processo que está nele (menos os ignorados e os baixados), com 2 s entre pedidos e 30 min no total. A publicação achada pelos dois caminhos aparece uma vez e diz por quais. No HTTP 429, espera o que o serviço pede (até 5 min) e repete uma vez; depois disso, o processo aparece como "não consultado", com o motivo. Evidência: cinco testes com servidor simulado em `dia/testes.rs`. O comando `zylos-cli djen` continua só pela OAB. aceite: uma manhã no DJEN real, com `crates/zylos-juridico-ferramentas/src/dia/processos.rs`.
- 91.4 🟡 Mesmo processo e mesmo texto (sem marcação, espaços e maiúsculas) em outro dia: as duas linhas mostram a data e a conta da outra e avisam que o prazo pode ter sido reaberto; o zylos não decide. A cancelada também é ligada e aparece como cancelada. Evidência: cinco testes em `dia/testes.rs`. aceite: uma republicação real, com `crates/zylos-juridico-ferramentas/src/dia/republicacao.rs`.
- 91.5 🟡 Conta que pula ponto facultativo mostra também a data mais cedo e o dia que a causou; a data principal não muda. Só o TJES tem pontos facultativos cadastrados. No dia de ponto facultativo que cai no carnaval, na Sexta-feira Santa ou em Corpus Christi, a data mais cedo conta o dia como útil. A lista municipal do TJES vira aviso no painel, nunca entra na conta. Evidência: `tests/facultativo.rs` (seis testes), leitura da página e `aviso_municipal_nao_muda_o_vencimento`. aceite: a página municipal aberta pelo programa no PC (o site recusa a nuvem com 403; se recusar também lá, o painel diz "não consultada"), com `crates/zylos-juridico/src/feriados_municipais.rs`.
- Rascunho do GPT-6.3 Astra pela GhostCLI, acertado por Claude Opus 5.6. Passe de simplificação do GPT-6.3 Astra: nada a mudar. Revisão do Opus 5.5 e do Fable 5.2: 30 apontamentos conferidos no código. Um procedia e foi consertado: cópias do mesmo dia com marcação diferente viravam duas linhas. Os outros não procedem ou são decisão registrada acima.

**Para a fila de merge:** depois que as linhas da F91 (#615) entrarem na tabela, 91.3, 91.4 e 91.5 vão a 🟡 e `docs/deriva/documentos-por-item.txt` ganha:

```
91.3 runbooks/rb-zylos-prazos-e-processos.md
91.4 runbooks/rb-zylos-prazos-e-processos.md
91.5 runbooks/rb-zylos-prazos-e-processos.md
```
