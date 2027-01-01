### 2027-01-01 — F99: prova com o Qwen4 de verdade (itens 99.1 a 99.6)

PR #NUMERO. Código no #724. Qwen4-35B-A3B Q2_K_XL no llama-server, na nuvem, uma rodada, com nomes, processos e contrato inventados.

- 🟡 99.1 não perder o fato novo (`crates/zylos-ferramentas/src/memoria.rs`): na troca de cidade (`mudou-01`), o bot respondeu com a cidade nova; a versão antiga também acertou, então o caso não mostra ganho. aceite: falta um bot no PC ouvir a troca.
- ✅ 99.2 perceber que o fato mudou (`crates/zylos-ferramentas/src/memoria.rs`): provado pela 99.3.
- ✅ 99.3 prova da memória em português (`evals/memoria-mudancas/casos.jsonl`, `examples/memoria_mudancas.rs`): 24 dos 60 casos, tirados por igual de cada tipo, com a memória de antes e a de depois. Lidas à mão, 20 certas antes e 22 depois; em "o que valia antes", 2 de 4 e 4 de 4. Com 24 casos e uma rodada, a diferença pode ser sorte. A nota automática dá 16 e 16: ela conta como erro a resposta certa que cita também o valor antigo.
- ✅ 99.5 conflito de interesses (`crates/zylos-juridico-ferramentas/src/conflito.rs`): na primeira rodada o bot pediu o CPF sem procurar e não mandou a parte contrária, porque o llama-server só aceita campo opcional na ordem do esquema. Com os campos obrigatórios, apontou os dois conflitos e não acusou o caso limpo.
- ✅ 99.6 contrato depois de assinado (`crates/zylos-juridico-ferramentas/src/contratos.rs`): na primeira rodada mandou o contrato sem o aviso prévio. Com os campos obrigatórios e null para o que não existe, guardou vigência, renovação, aviso prévio e a certidão trimestral, cada um com o trecho. A data do aviso no Painel do dia está no teste `contrato_guardado_so_com_o_que_esta_no_arquivo`.
