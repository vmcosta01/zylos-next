# Decisor em sombra

O decisor é um modelo que escolhe entre opções fixas em pontos de
decisão do sistema (roteador, juiz, triagem etc.), devolvendo
probabilidades. Ele ainda não decide nada sozinho: em modo sombra,
só registra o que teria escolhido, sem mudar o comportamento atual.

## Como ligar

Defina a variável de ambiente:

```sh
ZYLOS_DECISOR=sombra
```

O gateway então procura um bot chamado `decisor` (ou o nome em
`ZYLOS_DECISOR_BOT`). O bot deve usar um modelo pequeno e
barato do seu provedor. Os nomes mudam: veja os que existem hoje com
`zylos-cli provedores modelos ghostcli` (ou o nome de outro provedor) e
ponha um deles em `modelo` no `bot.toml`. Se o bot não existir ou o provedor
falhar, o gateway segue normalmente, sem decisor.

## Onde ficam os registros

Os registros ficam na pasta de dados do gateway, em `decisor/`,
um arquivo JSONL por dia (`decisor-AAAA-MM-DD.jsonl`). Cada linha
tem o caso, a escolha da regra atual e a distribuição do decisor
em sombra (ou o erro, se o modelo não respondeu).

## O que muda (e o que não muda)

Nada muda nas decisões: as regras continuam decidindo. O decisor
só observa e grava. Nos pontos de segurança (juiz, detector de
injeção e risco de comando), ele nunca manda sozinho — só soma
opinião ao registro.

O decisor atende até 8 casos ao mesmo tempo, cada um com no máximo
60 s. Se a fila (256 casos) encher, os casos novos são descartados
sem atrasar o caminho principal. Um erro ou pânico do decisor perde
só aquele caso.

O detector de injeção pode ser chamado várias vezes num mesmo pedido
(por exemplo, uma vez por campo que o juiz confere). Cada chamada é
uma decisão própria sobre um texto diferente e vira um caso separado.
