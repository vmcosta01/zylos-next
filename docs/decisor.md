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

**O comando no estado do risco.** O estado leva o comando enxuto: só ficam as palavras de uma
lista conhecida (`vocabulario_enxuto.txt`: programas, opções, pastas do sistema). Todo o resto
vira marca (`p1`, `p2`) e os números viram `N`, então nome, senha, endereço e caminho de pessoa
não chegam ao registro. A mesma palavra recebe a mesma marca dentro do comando. Antes, a sombra
guardava só os achados da regra: nos 214 casos de risco da 77.5 havia 18 estados com respostas
certas diferentes para o mesmo texto (58 casos), e nenhum decisor passaria de 88,8% de acerto.
Com o comando enxuto, não sobrou nenhum. `juntar` refaz o estado dos casos antigos sem pedir
notas de novo.

**Só situação inventada.** Estes arquivos não levam conversa, mensagem nem comando real, e não
entram no repositório.

## Comparar duas versões (77.7 e 77.11)

`zylos-cli decisor comparar` recebe os casos com a resposta certa e o que cada versão previu, e
termina com erro quando a nova não serve. As previsões são um arquivo JSONL com uma linha por
caso: `{"id":"...","notas":{"opcao":1.2,"outra":-0.4}}`, com a log-probabilidade ou a nota crua de
cada opção. Caso sem previsão é erro, para ninguém deixar de fora os difíceis.

As notas viram probabilidade com uma temperatura por ponto (ou a geral, com menos de 30 casos no
ponto). Metade dos casos ajusta a temperatura da outra metade, então nenhum caso ajuda a escolher
a temperatura com que é julgado.

| `--modo` | A nova passa quando |
| --- | --- |
| `troca` | melhora algum ponto e não piora nenhum |
| `quantizacao` | não perde mais de 1 ponto percentual de acerto (2 por opção), 0,01 de Brier nem 0,03 de ECE |
| `especialistas` | melhora algum ponto; a lista `pontos_melhores` diz onde usar o especialista |

"Melhorar" pede 30 casos no ponto, 2 pontos percentuais de ganho e o percentil 10 do ganho acima
de zero. Piora conta com qualquer número de casos. Sem `--atual`, a comparação é com a regra de
hoje, só nos pontos em que a regra escolhe uma opção.

`Especialistas` (`especialistas.rs`) manda cada caso ao decisor do seu ponto e usa o geral quando
não há um ou quando ele está fora do ar. O modelo de verdade entra com a 77.6 e a 77.8.

## A noite do decisor (77.10)

`zylos-cli decisor noite` faz uma rodada. Está desligado até existir `noite.toml` na pasta do
decisor (`~/.zylos/decisor`, ou `--pasta`):

```toml
autor = "bot-forte"                 # inventa as situações
professores = ["bot-a", "bot-b"]    # dão as notas; modelos diferentes entre si e do autor
pares = 10                          # pares novos por ponto com erro
erros_max = 10                      # erros mostrados ao autor por ponto
fracao_prova = 0.3                  # parte dos pares novos que vai para a prova
conjunto_inicial = "/caminho/saida" # treino.jsonl e validacao.jsonl da 77.5

[treino]                            # opcional: sem ele, a noite para com os exemplos prontos
comando = ["/caminho/treinar"]
limite_minutos = 240
receita = { modelo_base = "nome", metodo = "lora", ajustes = "" }
```

1. **Lê os erros** desde a última noite: primeiro os casos com desfecho que o decisor errou,
   depois os sem desfecho em que ele discordou da regra. Triagem de PRs e roteador ficam de fora:
   neles a resposta certa sai do código.
2. **Inventa exemplos.** O autor vê os erros e escreve pares novos; professores dão as notas pelo
   mesmo caminho da 77.5. O caso real não entra no conjunto.
3. **Treina.** O programa de fora roda numa pasta com `treino.jsonl` e `perguntas.jsonl` (a prova
   sem as respostas) e deixa `modelo/`, `previsoes-nova.jsonl` e, quando `ZYLOS_DECISOR_ATUAL`
   aponta a versão que vale, `previsoes-atual.jsonl`. Se falhar, espera 5 minutos, depois 30, e
   para na terceira falha igual.
4. **Compara e troca** com as regras de `troca`. Nenhum modelo forte grava peso: ele só escreve
   exemplos.

O estado do erro vai para os bots de `noite.toml` já mascarado, como vai o da sombra. O relatório
fica em `noites/<rodada>/manha.md` e as versões, em `versoes/`. A versão promovida ainda não
responde a nada: ligar o modelo ao zylos é a 77.8.
