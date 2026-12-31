# zylos-minutas

Contratos de ponta a ponta (F83.4 e 83.7), em cima do `zylos-word` e do `zylos-juridico`. Aqui não
há modelo: cada parte escreve a instrução para o modelo e confere o que ele respondeu.

```sh
zylos contrato ler contrato.docx
zylos contrato comparar v1.docx v2.docx
zylos contrato pedido contrato.docx --lado "a contratada" > pedido.md
zylos contrato marcar contrato.docx revisao.json --autor "Dra. Ana" --acervo <pasta>
zylos contrato proposta proposta.txt > pedido.md
zylos contrato montar proposta.txt campos.json --saida minuta.docx
```

- **Revisão:** sem lado dito, o modelo escolhe um, escreve por quê e segue. Cada ponto traz risco,
  base, redação e segunda opção, e cada cláusula numerada traz um parecer; o código diz quais
  ficaram sem. A base que não existe na lei sai; o trecho que não está no
  contrato não vai para o Word; a redação com regra vencida vira aviso.
- **Proposta:** um campo só entra com a cópia literal do pedaço que o prova. O que falta vira
  lacuna amarela; duas versões do mesmo dado derrubam as duas.
- **Bots:** `contrato.ler`, `contrato.comparar`, `contrato.marcar` e `contrato.montar`, com
  `ZYLOS_CORPUS_LEIS` e `ZYLOS_AUTOR_MARCAS`.

`cargo run -p zylos-minutas --example banca_contratos` monta os pedidos dos 12 contratos fictícios
com defeitos plantados e das 5 propostas, e confere as respostas.
