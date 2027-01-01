### 2027-01-01 — F99: fato que muda, contrato que vence e conflito de interesses (itens 99.1 a 99.7)

PR #NUMERO. Programado e testado na nuvem com dados inventados; revisado por outros dois modelos. Nenhum item rodou ainda com modelo de verdade no PC.

- 🟡 99.1 não perder o fato novo (`crates/zylos-ferramentas/src/memoria.rs`): só é repetição a frase que não diz nada que a guardada já não diga, na mesma ordem. aceite: falta um bot no PC ouvir a troca de cidade.
- 🟡 99.2 perceber que o fato mudou (`crates/zylos-ferramentas/src/memoria.rs`): mostra até três lembranças parecidas e diz como trocar. aceite: falta a prova da 99.3 com modelo de verdade.
- 🟡 99.3 prova da memória em português (`evals/memoria-mudancas/casos.jsonl`, `examples/memoria_mudancas.rs`): 60 casos. aceite: falta a nota com modelo de verdade.
- ➖ 99.4 uma resposta só para mensagens seguidas: já feito na 35.10.
- 🟡 99.5 conflito de interesses (`crates/zylos-juridico/src/conflito.rs`, `crates/zylos-juridico-ferramentas/src/conflito.rs`): procura nome e CPF ou CNPJ em processos, publicações e contratos de honorários, com o lado de cada parte. aceite: o caso fictício passa no teste; falta um bot no PC.
- 🟡 99.6 contrato depois de assinado (`crates/zylos-juridico/src/contrato_assinado.rs`, `crates/zylos-juridico-ferramentas/src/contratos.rs`, `apps/zylos-cockpit/src/components/painel_dia.rs`): avisos no Painel do dia, cada regra com o trecho conferido no arquivo. aceite: a data do aviso prévio passa no teste; falta um bot no PC.
- 🟡 99.7 Word mais difícil nos testes (`crates/zylos-word/src/leitura.rs`, `crates/zylos-word/tests/dificeis.rs`): 2.215 de 2.218 arquivos do Everything foram lidos; 38 perdiam texto de campo, grupo de formas ou caixa com tabela, e foram consertados. 14 ficam como teste. 706 viraram PDF sem erro. Limites: 3 arquivos com XML de prefixo fora do comum são recusados com mensagem, e a aparência do PDF não foi comparada com a do Word.
