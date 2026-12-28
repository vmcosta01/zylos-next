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

## Exemplos inventados e rotulados por modelos fortes (77.5)

Antes de haver decisões reais em número suficiente, o decisor pequeno (77.6) precisa de
exemplos. O comando `zylos-cli decisor exemplos` cuida deles em três passos. Ele não fala com
modelo nenhum: grava pedidos em arquivos `.md` e lê as respostas da mesma pasta, então os
pedidos podem passar por qualquer fila.

1. `criar`: pedidos para um modelo inventar situações em **pares contrafactuais**, a mesma
   situação com um campo só trocado. Em cerca de 1 par em 4 a troca não muda a decisão.
2. `rotular`: monta cada caso com a mesma função que a regra de produção usa, mascara dados
   pessoais e grava um pedido por lote e por professor. O professor não vê a resposta
   pretendida nem o outro lado do par.
3. `juntar`: a média dos professores vira o alvo suave (`alvos`). Sai o caso com menos de dois
   professores, com professores distantes (variação total acima de 0,5) ou cuja média não
   aponta para a resposta pretendida. Os dois lados de um par ficam sempre no mesmo conjunto.

Triagem de PRs e roteador não gastam modelo: a resposta certa sai do código
(`fonte: regra_exata`). No roteador entram só as políticas custo, latência e tarefa com volta
leve; nas outras a escolha não se deduz do estado.

A receita vem do artigo [arXiv 2610.17205](https://arxiv.org/abs/2610.17205). Nele, tirar as
perguntas rotuladas por modelos custou 1,9 ponto (com margem de 2,2), e trocar o alvo suave
pelo duro quase não mudou o resultado. Por isso cada linha guarda os dois: `alvos` e `alvo`.
As opções devem ser embaralhadas no treino: em produção, o roteador lista primeiro a escolha
da regra.

**Limite do risco de comando.** A sombra não guarda o comando, só os achados da regra, o
programa e o número de partes. O professor julga pelo comando (`contexto`, que também sai na
linha), mas o decisor, em produção, só vê o estado. Na rodada de 28/12, 14 de 84 estados de
risco do treino tinham respostas certas diferentes para o mesmo texto. Antes do 77.6, é preciso
decidir se o estado passa a levar o comando mascarado; sem isso, o decisor desse ponto só
aprende até onde a regra já vê.

**Só situação inventada.** Estes arquivos não levam conversa, mensagem nem comando real, e não
entram no repositório.
