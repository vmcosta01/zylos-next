# Runbook: contratos em Word, minutas, comparação (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-word`, `crates/zylos-minutas`, `crates/zylos-juridico`

## 1. O que é

O zylos lê contratos em Word como eles estão, com as alterações marcadas, os comentários, as notas e os números das cláusulas. Ele devolve o contrato com as mudanças marcadas emnome do advogado, compara duas versões sem marcas e revisa cláusula por cláusula do ponto de vista de um lado declarado.

O zylos também monta a minuta a partir de uma proposta comercial, confere citações contra o acervo e usa fichas de contratos, sociedades e família. As regras vencidas que os modelos repetem ficam numa lista própria. Os itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

## 2. Nível Júnior: passo a passo

Para ler um contrato:

1. Abra o terminal e digite `zylos-cli contrato ler <ARQUIVO>`.
2. Confira a saída: o contrato aparece com as alterações marcadas, os comentários e os números das cláusulas.
3. Se o arquivo não abrir, pare e peça ajuda. Não tente adivinhar o caminho.

Para comparar duas versões:

1. Digite `zylos-cli contrato comparar <ANTES> <DEPOIS>`.
2. Confira o que mudou: número, prazo, negação e obrigação são destacados.
3. Se as duas versões forem iguais, não há mudança para mostrar. Se algo não fizer sentido, pare e peça ajuda.

Para revisar um contrato:

1. Digite `zylos-cli contrato pedido <ARQUIVO> --lado <LADO>`.
2. O comando escreve a instrução para um modelo revisar o contrato.
3. Depois de receber a revisão, digite `zylos-cli contrato marcar <ARQUIVO> <REVISAO>`.
4. Confira os dois arquivos gerados: o marcado e o limpo. Abra no Word e confira se aceitar tudo dá o texto limpo e se recusar tudo devolve o original.
5. Se algo não bater, pare e peça ajuda.

Para montar uma minuta a partir de uma proposta:

1. Digite `zylos-cli contrato proposta <PROPOSTA>`.
2. O comando escreve a instrução para um modelo tirar os campos da proposta.
3. Depois, digite `zylos-cli contrato montar <PROPOSTA> <CAMPOS>`.
4. Confira a minuta gerada. O que não tem prova na proposta aparece como lacuna visível, nunca como valor inventado.
5. Se faltar campo, pare e peça ajuda.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos

| Comando | O que faz |
|---|---|
| `zylos-cli contrato ler <ARQUIVO>` | Mostra o contrato com as alterações marcadas, os comentários e os números |
| `zylos-cli contrato comparar <ANTES> <DEPOIS>` | Mostra o que mudou entre duas versões, com ou sem marca |
| `zylos-cli contrato pedido <ARQUIVO>` | Escreve a instrução para um modelo revisar o contrato |
| `zylos-cli contrato marcar <ARQUIVO> <REVISAO>` | Confere a revisão do modelo (JSON) e grava o contrato marcado, o limpo e o relatório |
| `zylos-cli contrato montar <PROPOSTA> <CAMPOS>` | Confere os campos (JSON) contra a proposta e grava a minuta em Word |
| `zylos-cli contrato proposta <PROPOSTA>` | Escreve a instrução para um modelo tirar os campos de uma proposta comercial (texto) |
| `zylos-cli citacoes --acervo <ACERVO> [ARQUIVO]` | Confere as citações de lei de um texto contra o acervo local (sem rede, sem modelo) |
| `zylos-cli peca ficha [NOME]` | Mostra a ficha de uma peça ou lista todas as fichas |
| `zylos-cli peca conferir <ARQUIVO>` | Confere se a peça tem o que a ficha dela pede |

### Variáveis e opções

| Nome | Para que serve |
|---|---|
| `--lado <LADO>` | Declara o lado da revisão do contrato |
| `--autor <AUTOR>` | Nome do autor das marcas de revisão |
| `--acervo <ACERVO>` | Acervo local usado para conferir citações |
| `--saida <SAIDA>` | Caminho de saída da minuta em Word |

### Ferramentas

| Ferramenta | O que faz |
|---|---|

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O contrato não abre | Caminho errado ou arquivo não é Word | Confira o caminho e o arquivo |
| A revisão não aparece | A revisão ainda não foi gerada | Rode `zylos-cli contrato pedido <ARQUIVO>` primeiro |
| "a revisão não diz que leu estas cláusulas" | O modelo pulou cláusulas numeradas | Peça a revisão de novo ou leia você as cláusulas listadas |
| "o ponto diz que é ilegal, mas nenhuma lei foi confirmada" | O modelo não citou lei, ou a que citou caiu na conferência | Confira a lei antes de usar o ponto |
| A ferramenta `contrato.marcar` recusa a revisão | Falta dizer o lado defendido | Declare o lado e chame de novo |
| A minuta tem lacunas | A proposta não tem prova para o campo | Complete a proposta e rode de novo |
| A comparação não mostra nada | As duas versões são iguais | Confira se os arquivos são diferentes |

## 4. Nível Sênior: decisões, limites e riscos

O leitor de Word mostra o documento como ele é: alterações marcadas, comentários, notas e números de cláusula. O texto é cortado em pedaços para o modelo de IA e para a busca, e cada marca diz sozinha o que é e de quem.

A edição devolve dois arquivos: o marcado, com inclusões, exclusões e comentários do Word, e o limpo, com as nossas marcas aceitas. As marcas dos outros não mudam. As posições contam chars do texto atual do parágrafo, como ele fica com tudo aceito.

A comparação de duas versões sem marcas destaca mudanças em número, prazo, negação e obrigação. A revisão cláusula por cláusula é feita do ponto de vista de um lado declarado, e a conferência verifica se o trecho existe no contrato, se a base existe na lei e se a redação sugerida não usa regra vencida.

O modelo dá um parecer curto para cada cláusula numerada do corpo do contrato: favorece, pesa contra ou é neutra para o lado. O código compara os pareceres com as cláusulas do contrato e diz quais ficaram sem. O parecer prova que a cláusula foi respondida, não que foi bem lida. Cláusula sem número e o que vem depois do primeiro anexo ficam fora dessa conta.

A lista de regras vencidas foi conferida em 2026-12-23. A montagem da minuta só usa campos provados pela proposta, com cópia literal do pedaço que prova cada campo. O que não tem prova vira lacuna visível, nunca um valor inventado.

Limites: os itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real. A revisão por cláusula achou 129 de 144 defeitos e tratou 19 de 36 cláusulas válidas como problema. A lista de regras vencidas achou 16 de 26 frases vencidas e 1 alarme falso em 26 certas na primeira medição, e 52/52 e 50/50 depois do ajuste.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 83.1 | Ler o contrato como ele é. O leitor de Word mostra o que foi incluído, excluído, comentado e as notas, com os números das cláusulas. | `crates/zylos-word` |
| 83.2 | Devolver o contrato com marcas de revisão. Altera, inclui, exclui e comenta no nome do advogado, com cópia marcada e cópia limpa. | `crates/zylos-word` (`contrato.marcar`) |
| 83.3 | Comparar duas versões sem marcas. Mostra o que mudou entre a versão enviada e a nova, com destaque para número, prazo, negação e obrigação. | `crates/zylos-word` (`contrato.comparar`) |
| 83.4 | Revisar cláusula a cláusula, de um lado declarado. Para cada cláusula: risco para o lado, base legal e sugestão. | `crates/zylos-minutas` |
| 83.5 | Lista de regras vencidas. Frases que os modelos repetem e já não valem (quórum, prazo, competência). | `crates/zylos-juridico/src/vencidas.rs` |
| 83.6 | Fichas de contratos, sociedades e família. No formato das fichas da F82: contrato de prestação de serviços, confidencialidade, contrato social, acordo de sócios, divórcio, partilha, guarda e pensão. | `crates/zylos-juridico/src/fichas/` |
| 83.7 | Da proposta comercial ao contrato. Cada campo da proposta vai para a cláusula certa, com prova literal. | `crates/zylos-minutas` (`contrato.montar`) |

## Ver também

- [POP — Revisar contrato em Word (Procedimento Operacional Padrão)](../playbooks/pop-contrato-revisar.md)
- [RB-zylos-juridico: rotinas jurídicas (F64, F66, F82 e F86)](rb-zylos-juridico.md)
