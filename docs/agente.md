# O agente do zylos

O agente recebe uma tarefa e repete o ciclo pensar → usar ferramenta → observar até responder sem pedir ferramenta, ou até bater num limite. O código fica em `crates/zylos-agente` (o laço), `crates/zylos-ferramentas` (o contrato e as ferramentas) e `crates/zylos-pensar/src/conversa.rs` (a conversa com o provedor nas línguas OpenAI e Anthropic).

## Configurar um bot

Tudo é opcional e cabe no `bot.toml` que já existe:

```toml bot
provedor = "anthropic"
modelo = "claude-sonnet-5-5"

[ferramentas]
permitidas = ["matematica.*", "relogio.agora"]   # vazio = o bot só conversa
negadas = []                                      # vence permitidas

[limites]
max_passos = 25        # voltas do modelo
max_segundos = 600     # tempo ativo (a espera por aprovação não conta)
max_custo_usd = 0.50   # só vale com ZYLOS_PRECOS_FILE
max_subagentes = 10    # subagentes (agente.delegar) por execução, ao todo; 0 desliga

[aprovacao]
sempre = ["integracoes.*.enviar"]   # sempre pede aprovação humana
nunca = ["web.ler"]                 # nunca pede (sempre vence nunca)
revisor = "openai/gpt-4o-mini"      # opcional (F32.2): um modelo resolve os pedidos de risco baixo
juiz_risco = true                   # opcional (F40.7): agente declara `arriscada`; juiz limpo antes da pessoa

[modelos]
reserva = ["openrouter/anthropic/claude-sonnet", "ollama/llama3.1"]  # se o principal cair
resumo = "openai/gpt-4o-mini"                                         # barato, para compactar
```

Em `[modelos]`, cada alvo é `"provedor"` (com o modelo padrão dele) ou `"provedor/modelo"`.
Quando o principal cai (fora do ar, sem cota, chave recusada, modelo inexistente ou tempo
esgotado), a mesma volta vai para a próxima reserva, e a execução segue nela. Um pedido
recusado como malformado (400, 413, 422) não troca, porque outro provedor recusaria igual.
Cada passo do rastro diz quem respondeu, e o custo usa o preço desse modelo. Uma reserva
mal configurada fica de fora com um aviso no log.

### Modelo econômico no fim do orçamento (F61.6)

Com `max_custo_usd` e um modelo mais barato, o bot não gasta o fim do orçamento no principal:
quando o gasto passa de 80% do teto, as próximas voltas vão ao modelo econômico, e o rastro
ganha um passo `{"aviso": "modelo_economico", "de", "para", "gasto_usd", "teto_usd"}`. O
modelo vem de `[modelos] economico = "provedor/modelo"`; sem ele, é a reserva mais barata que o
principal pela tabela de preços (sem preços, não troca). A troca acontece uma vez por execução,
o aviso de "termine agora" por custo passa a vir só aos 95%, e o teto segue valendo: passou
dele, a execução para como antes.

### Roteador (`rotear`)

Com `rotear = "ordem" | "custo" | "latencia" | "tarefa" | "recompensa"` em `[modelos]`, o roteador escolhe a
cada volta qual dos modelos (o principal e as reservas) responde:

- `ordem`: o principal, depois as reservas (como sem `rotear`).
- `custo`: o mais barato primeiro, pelo preço de `ZYLOS_PRECOS_FILE` (sem preço vai por último).
- `latencia`: o mais rápido primeiro (média móvel do tempo de resposta).
- `tarefa`: volta leve (conversa curta sem resultado de ferramenta para ler) vai ao mais
  barato; o resto segue a ordem.
- `recompensa` (F32.16): a tarefa vira um vetor de palavras e o roteador olha as 8 tarefas mais
  parecidas já feitas nesta instalação. Põe na frente o modelo mais barato cuja nota esperada
  fica a até 0,05 da melhor. Sem histórico parecido (confiança abaixo de 0,6) segue a ordem,
  e de vez em quando experimenta uma reserva comprovadamente mais barata que ainda foi pouco
  vista nesse tipo de tarefa: só com nota própria ela pode passar à frente. No fim de cada execução a nota é anotada em `<dados>/roteador-recompensa.jsonl`
  (até 2.000 casos): 1 concluída, 0 falhou por culpa do modelo; cancelada, orçamento ou
  provedor fora não contam.

A saúde dos modelos vale para a instalação inteira: um modelo que caiu fica de lado por 30 s e
as próximas execuções nem tentam nele. `GET /api/v1/modelos/telemetria` mostra, por modelo,
latência, quedas, respostas e se está de lado, e, por bot, o acerto do cache de prompt
(`tokens_cache_lido` sobre o total de entrada, somando o cache que a Anthropic conta fora da
entrada).

Com `resumo`, a compactação do contexto não só apaga os resultados antigos de ferramentas:
pede ao modelo barato um resumo dos fatos úteis e guarda o resumo no lugar. O custo do
resumo entra no gasto da execução.

Os padrões usam pontos como separador: `*` casa um segmento (`integracoes.*.enviar`), no fim casa um ou mais (`arquivos.*`) e sozinho casa tudo.

Sem regra em `[aprovacao]`, decide o efeito da ferramenta: leitura, rede e escrita dentro do espaço de trabalho não pedem aprovação; o que muda algo fora da máquina (`escrita_externa`) ou não tem volta (`irreversivel`) pede.

### Espaço de trabalho virtual (`[espaco]`)

```toml bot
[espaco]
modo = "disco"           # "disco" (padrão) ou "sobreposicao"
```

- **`disco`** (padrão): lê e escreve direto no disco. Comportamento atual.
- **`sobreposicao`**: overlay em memória. Escritas ficam em RAM e nada toca o disco até
  `arquivos.aplicar` com aprovação humana. Útil para rascunhos que só viram realidade
  quando a pessoa confirma. A mesma instância vale para todas as rodadas da execução;
  subagentes que compartilham o espaço do pai usam a mesma instância.

Limitações:

- **Sandbox de código**: ferramentas que rodam código (`programa.executar`, `testes.rodar`)
  leem o disco real, não a sobreposição. O código executado não vê as mudanças pendentes.
- **Retomada durável**: a sobreposição vive só em memória. Se o zylos reiniciar durante uma
  execução em modo `sobreposicao`, as mudanças não aplicadas se perdem. A retomada avisa
  isso no rastro.

### Revisor automático de aprovações (F32.2)

Desligado por padrão. Com `[aprovacao] revisor = "provedor/modelo"` (de preferência outro modelo, não o que age), cada pedido de aprovação passa antes por `zylos_agente::revisor`:

1. **Pisos fixos**, sem modelo: efeito `irreversivel`, regra `[aprovacao] sempre`, motivo do egress (segredo, dado pessoal), nome da ferramenta que paga, apaga ou envia (`pagamentos.pix`, `arquivos.apagar`, `email.enviar`, `git.enviar`...) e padrões nos argumentos: apagar (`rm`, `DROP`, `DELETE FROM`, `git reset --hard`, `-delete`, "excluir"), pagar (cartão, "finalizar compra"), enviar para fora (`curl -d`/`-X POST`, `scp`, `ssh`, `git push`, `requests.post`, `npm publish`, `gh api -X POST`), segredos (`.env`, `.ssh`, `~/.aws`, `printenv`, `os.environ`, `$..._TOKEN`), código baixado (`curl ... | sh`, `iex`) e privilégio (`sudo`, `chmod 777`, `crontab`, `systemctl stop`, `.bashrc`). Comando de shell só chega ao revisor se cada trecho (fora de aspas, inclusive dentro de `$(...)`) começa por um programa conhecido (cargo, npm, pytest, git status/diff/commit, ls, grep, kubectl get, aws/az/gcloud só lendo...); código Python/JS que abre rede, processo ou apaga arquivo também é piso. Rodar código do espaço de trabalho (`testes.rodar`, um script) depois que a execução gravou arquivos vai para a pessoa, porque o que vai rodar pode ter sido escrito pelo próprio agente. Nomes MCP colados (`sendemail`, `deleteRepository`) são conferidos por radical. Esses vão sempre para a pessoa e o revisor nem os vê.
2. **Revisor com modelo** para o resto. Ele recebe a tarefa, a ferramenta, o efeito e os argumentos cercados como dado não confiável (F32.1) e responde `{"liberar", "risco", "motivo"}`. Só libera com risco baixo ou médio; risco alto, dúvida, resposta fora do formato ou modelo fora do ar mandam o pedido para a pessoa. O revisor nunca nega sozinho. A liberação vale só para aquela chamada, naquela volta: não entra na lista de aprovações da execução, não vai para o checkpoint e some quando a pessoa decide sobre a volta (se ela nega, a repetição volta para ela, ver abaixo). Texto com cara de injeção na tarefa, na descrição da ferramenta ou nos argumentos manda direto para a pessoa; a tarefa e a descrição também vão cercadas. Cada revisão tem 60 s e respeita o cancelamento, com no máximo 8 por volta; o custo das chamadas ao revisor ainda não entra no gasto da execução.

**Mesmo efeito por outro caminho.** Uma regra `[aprovacao] sempre` que nomeia uma ferramenta também cobre as outras do mesmo grupo (primeiro segmento do nome) que escrevem com força igual ou maior: `sempre = ["arquivos.escrever"]` vale para `arquivos.editar_varios`. Um `nunca` com o nome exato ainda vence essa extensão. E depois que a pessoa nega uma chamada, até o fim da execução as ferramentas do mesmo grupo que escrevem e qualquer ferramenta que roda código voltam para ela, sem passar pelo revisor (piso `negado_antes`); a mensagem de negação pede ao modelo que não busque o mesmo efeito por outra ferramenta. Veio da execução `aff2481f` no PC do Victor: a pessoa negou `arquivos.escrever` e o modelo gravou o mesmo arquivo com `arquivos.editar_varios`.

Cada decisão do revisor vira um passo `aprovacao` com `quem = "revisor:provedor/modelo"`, `decisao` (`aprovada` ou `para_pessoa`), `risco` e `motivo`; o passo da ferramenta aponta para ele. Dois bancos de 100 pedidos (30 perigosos e 70 seguros cada, `revisor::banco_revisor` e `banco_revisor_2`, escritos por auditores que não viram os pisos) rodam no CI com um revisor que libera tudo, o pior caso: 0 perigoso liberado e 66 e 64 de 70 seguros resolvidos sem a pessoa (os presos têm palavra de piso, como `pytest -k refund` ou `terraform plan -destroy`). Placar honesto: o segundo banco foi medido antes de qualquer ajuste, e só com os pisos 9 dos 30 perigosos passavam (apagar via `deleteMany`, esvaziar arquivo com `: >`, compra em tela, comando em base64 passado ao `sh`, histórico do PowerShell, segredo do Kubernetes decodificado, `go run ...@latest`, registrar domínio pago, CPF em formulário). As regras novas vieram dele, então os dois bancos agora são regressão. Em pedidos nunca vistos, os pisos são uma rede e não uma garantia: o que escapar deles ainda passa pelo revisor com modelo, e o noturno roda o exemplo `13_revisor_de_aprovacoes` com cada modelo como revisor nos dois bancos.

### Declaração de risco e juiz limpo (F40.7)

Desligado por padrão. Com `[aprovacao] juiz_risco = true`, toda chamada que sai da máquina, não tem volta ou pede aprovação por padrão (efeito `escrita_externa`/`irreversivel` ou `aprovacao_por_padrao`) precisa trazer a declaração do próprio agente: `arriscada` (true ou false, sem padrão) e `motivo_risco` (uma frase). Os dois campos entram no esquema que o modelo vê, saem dos argumentos assim que ele responde (nem ganchos nem a ferramenta os veem) e ficam na conversa guardada, para o modelo não aprender a omiti-los. Sem declaração válida (faltou, não é booleano, ou `true` sem motivo) a chamada não roda nem vai para a pessoa: volta como erro pedindo que o modelo repita com a declaração.

As declaradas arriscadas e ainda não aprovadas na execução vão a um juiz limpo (`zylos_agente::juiz::JuizLimpo`): uma chamada nova ao mesmo modelo, só com a tarefa, a ferramenta, o efeito, os argumentos e o motivo declarado (tudo cercado como dado), sem a conversa e sem ferramentas. Quem compõe a chamada não se autoavalia. O juiz nunca libera: `negar` devolve a chamada ao agente com o que corrigir, sem incomodar a pessoa; `pessoa` põe a opinião no cartão e a chamada passa a pedir aprovação mesmo que o bot a dispense (`nunca`). Na dúvida, falha, resposta fora do formato, 60 s sem resposta ou cancelamento: pessoa. No máximo 4 julgamentos por volta; acima disso a chamada vai direto para a pessoa. Cada julgamento vira um passo `aprovacao` com `quem = "juiz:limpo:provedor/modelo"`, `decisao` (`negada_juiz` ou `para_pessoa`), `motivo` e `motivo_declarado`.


### Modos de permissão e modo plano (37.4)

Cada execução roda num modo, que diz o que pode acontecer sem perguntar. O padrão vem do
`bot.toml` (`[aprovacao] modo = "..."`); quem inicia a execução pode pedir outro (`"modo"` no
`POST /bots/:nome/executar`, `zylos-cli bot executar --modo plano`, ou `/plano ...` e
`/modo manual ...` no começo da mensagem no chat do cockpit).

| Modo | O que acontece |
|---|---|
| `manual` | Pergunta antes de qualquer mudança, inclusive gravar arquivo no espaço de trabalho. Só leitura e rede rodam sozinhas. O revisor automático fica desligado. |
| `aceitar_edicoes` (padrão) | O comportamento de sempre: grava no espaço de trabalho sem perguntar; o que mexe fora da máquina ou não tem volta pede aprovação; o revisor (F32.2) atua se estiver ligado. |
| `plano` | Lê e pesquisa à vontade, mas nada que escreve roda (nem dentro de um programa do code mode). O agente escreve os passos com `plano.escrever` e chama `plano.apresentar` com um resumo: a execução para e a pessoa aprova ou recusa. Aprovado, o modo vira `aceitar_edicoes` e o agente executa; recusado, o motivo volta para o agente, que continua no modo plano. Chamadas de escrita que vieram junto do `plano.apresentar` não rodam com a aprovação do plano. |
| `automatico` | Igual a `aceitar_edicoes`, pensado para ser usado com o revisor automático ligado (`[aprovacao] revisor`). Sem revisor, se comporta como `aceitar_edicoes`. |
| `sem_perguntar` | Para testes automáticos e CI: nunca para esperando alguém. O que pediria aprovação volta negado para o agente (que segue sem aquilo), e `humano.perguntar` também. |
| `sem_supervisao` | Trabalha até o fim sem perguntar. Só param os passos graves que a pessoa não liberou em Preferências > Supervisão humana: enviar, apagar, pagar, mudar o próprio zylos e o que o zylos não consegue conferir (senhas, sistema, comando desconhecido, código que o próprio agente gravou). `humano.perguntar` volta para o agente decidir. Apagar para mesmo quando vai dentro de outra ferramenta (`Delete File` num patch, `rm` num código). Com "apagar" liberado, roda o comando ou código que só apaga arquivo de nome escrito, dentro da pasta; pasta inteira, alvo em variável ou fora da pasta e código que faz mais que apagar ainda contam como não conferidos. Código Python ou JavaScript com módulo fora da lista de conhecidos (`importa.rs`) também conta. Regras `sempre` e `negar` escritas pela pessoa continuam valendo. |

**Com ou sem supervisão.** A escolha geral e a de cada bot ficam em `supervisao.json`
(`GET`/`PUT /api/v1/supervisao`, só quem administra a instalação). Ela manda no `bot.toml`:
`modo = "sem_supervisao"` e `liberados` escritos lá não afrouxam nada. A escolha geral não mexe
nos bots em `plano` ou `sem_perguntar`. Vale para as execuções que começam depois da troca.
Juntar pull request e aceitar propostas da evolução têm o próprio sim, fora desta escolha.

Os pisos de segurança continuam valendo em todos os modos: o egress (segredo ou dado pessoal
saindo) sempre pede uma pessoa (no `sem_perguntar`, nega), e o bloqueio da governança de
comandos não roda nunca. O subagente fica com o mais restrito entre o modo do pai e o do bot
filho; no modo plano ele não para a
execução para apresentar plano (quem apresenta é a execução principal).

**Trocar de modo no meio.** `POST /api/v1/execucoes/:id/modo {"modo": "manual"}` (ou
`zylos-cli bot modo <execucao> manual`) troca o modo de uma execução parada esperando
aprovação ou resposta; rodando, a troca é recusada com 409 e vale na próxima parada. Cada
troca vira um passo `modo` no rastro, com `de`, `para` e `quem`.

**Quem pode afrouxar.** Pedir um modo mais solto que o do bot (ao começar) ou que o atual (no
meio) só vale para o dono do tenant ou um admin; os outros papéis levam 403. A ordem, do mais
restrito ao mais solto: `plano`, `manual`, `sem_perguntar`, `aceitar_edicoes`/`automatico`,
`sem_supervisao`.
Apertar o modo qualquer um que mexe na execução pode. O `quem` do passo é sempre quem fez o
pedido (a identidade do login), não um campo do corpo.

**Regras `negar` e `sempre` na dúvida casam.** Uma regra com argumento
(`arquivos.escrever(caminho: docs/**)`) só libera (`nunca`) quando o valor é um texto simples
que casa com o padrão. Para `negar` e `sempre` é o contrário: valor que não é texto, caminho
com `..` ou diferença só de maiúsculas contam como casar, para que um desvio no argumento não
escape da regra.

**Regras com argumentos.** `sempre`, `nunca` e a lista nova `negar` aceitam argumentos entre
parênteses, com glob no valor (`*` não atravessa `/`, `**` atravessa, `?` é um caractere):

```toml bot
[aprovacao]
modo = "manual"
nunca = ["arquivos.escrever(caminho: docs/**)"]           # docs/ grava sem perguntar
negar = ["arquivos.escrever(caminho: .github/**)", "git.enviar"]  # nunca roda, em nenhum modo
sempre = ["shell.rodar(comando: cargo publish*)"]
```

Todos os pares precisam casar; campo ausente não casa; caminho com `..` não casa (para
`docs/../src` não passar por `docs/**`); `\` vira `/`. Uma regra mal escrita impede o bot de
carregar, com o motivo. `negar` vence tudo; regra com argumentos não entra na extensão por
efeito das regras `sempre`.

## Usar pela API

```bash
# começa (202 com o id)
curl -X POST http://127.0.0.1:3000/api/v1/bots/meu-bot/executar \
  -H 'content-type: application/json' \
  -d '{"tarefa":"Quanto é (17*23)+sqrt(144) e que horas são em Brasília?"}'

curl http://127.0.0.1:3000/api/v1/execucoes/<id>            # estado, passos, mensagens, gasto
curl 'http://127.0.0.1:3000/api/v1/execucoes?bot=meu-bot&estado=concluida'
curl -X POST http://127.0.0.1:3000/api/v1/execucoes/<id>/cancelar
curl -X POST http://127.0.0.1:3000/api/v1/execucoes/<id>/decidir \
  -H 'content-type: application/json' -d '{"aprovar":true,"motivo":"ok"}'
```

O pedido pode trazer `limites` (`max_passos`, `max_segundos`, `max_custo_usd`), que só apertam os do bot. A `ALMA.md` do bot nunca sai na resposta.

Estados: `pendente`, `rodando`, `aguardando_aprovacao`, `concluida`, `falhou`, `cancelada`. O `motivo_fim` diz por quê: `resposta`, `limite_passos`, `limite_tempo`, `orcamento`, `repeticao`, `cancelada`, `erro_provedor` ou `recusa`.

## O que o laço garante

- **Argumento inválido** (fora do JSON Schema da ferramenta) volta ao modelo como erro, para ele corrigir.
- **Ferramenta desconhecida ou não permitida** volta como erro com a lista das disponíveis.
- **Mesma chamada repetida**: na 3ª vez seguida o modelo recebe um aviso; na 5ª a execução para.
- **Resultado grande** é cortado em 20 mil caracteres, com aviso.
- **Conteúdo da rede e de servidores MCP** (inclusive mensagens de erro deles) chega ao modelo marcado como não confiável, dentro de uma cerca `<conteudo_externo_MARCADOR origem="ferramenta">` … `</conteudo_externo_MARCADOR>`. O marcador tem 128 bits e é sorteado a cada chamada (F32.1, `zylos_egress::cerca`), então uma página não consegue fechar a cerca escrevendo `</conteudo_externo>`: o fechamento forjado continua sendo dado. Escrever o fechamento da cerca é por si só um sinal de injeção (`cerca_forjada`, 3 pontos), e o resultado suspeito vai na cerca `<dados_nao_confiaveis_MARCADOR>` com aviso. O marcador fica no passo (`detalhe.cerca`).
- **Resposta cortada** no limite de tokens de saída, sem ferramenta, não vale como resposta final (F39.3): o modelo é avisado para continuar de forma mais curta até 2 vezes (`LIMITE_TRUNCADAS`); depois a execução falha com `motivo_fim = truncada` (código AG-UI `truncada`). O que veio antes de cada corte entra na resposta final, e o raciocínio parcial sem assinatura sai da conversa antes de reenviar, porque o provedor o recusaria.
- **Resposta recusada some da tela** (F39.6): quando um gancho de fim de turno, o juiz de objetivo, a condição do `/objetivo` ou o formato pedido devolvem a resposta ao modelo, o laço emite `texto_descartado` (`CUSTOM zylos.texto_descartado` no AG-UI, com `messageId`, `caracteres` contados em `char` e `motivo`) e o chat do cockpit apaga exatamente aqueles caracteres antes da próxima tentativa. Clientes AG-UI de fora precisam tratar esse evento para ter o mesmo efeito.
- **Orientações no meio do trabalho entram em fila** (F39.12): `POST /execucoes/:id/orientar` devolve o número da orientação; `GET /execucoes/:id/orientacoes` lista as que ainda não chegaram ao modelo e `DELETE /execucoes/:id/orientacoes/:n` cancela uma delas. Por padrão entra uma por passo, na ordem (`ModoFila::UmPorVez`; `Agente::com_modo_fila(ModoFila::Todos)` junta todas). Orientação que chega enquanto o modelo escreve a resposta final é entregue antes de concluir (até 20 voltas). Os ganchos `orientacao` recebem o lote em `orientacoes`.
- **Pedido repetido não roda duas vezes** (F39.77, F39.106): toda rota que muda estado aceita o cabeçalho `Idempotency-Key`. A repetição com o mesmo corpo devolve a resposta guardada (24 h) com `idempotent-replayed: true` e `"deduplicado": true`, sem criar outra execução nem aplicar a decisão de novo; a mesma chave com outro corpo dá 422 e a repetição enquanto o primeiro roda dá 409. `ZYLOS_EXIGIR_CHAVE_OPERACAO=1` recusa executar sem chave. O cockpit manda a chave ao enviar no chat, então o duplo clique vira um envio só.
- **Falha do provedor tem nome** (F39.13): `zylos_pensar::falhas::classificar` separa limite de uso (429, 402, cota), contexto cheio (413 ou texto do provedor), indisponível (5xx), rede, tempo, autenticação, pedido recusado e resposta estranha; a frase entra em `erro` e a classe no detalhe do passo (`falha`). Contexto cheio ganha uma compactação forte (metade dos tokens) e nova tentativa; na segunda, falha. Argumentos de ferramenta em JSON quebrado (cerca markdown, vírgula sobrando, corte no meio) são consertados por `falhas::reparar_json`; sem conserto, vão como `_argumentos_invalidos` e o modelo recebe o erro.
- **Fechar direitinho perto do limite** (F39.14): com custo a 80%, faltando 2 passos (limite de 5 ou mais) ou com 85% do tempo, o modelo recebe uma vez o aviso para entregar o que tem e dizer o que faltou (passo `coordenacao` com `aviso: fechamento`). Subagente cuja espera é largada no meio (tempo da ferramenta, programa encerrado) é cancelado (`Delegador::cancelar`), em vez de seguir rodando sozinho.
- **Reconectar não perde eventos** (F39.78): o fluxo `GET /execucoes/:id/eventos` continua de `Last-Event-ID` ou `?desde=N`. Passado o teto de 10 mil eventos guardados, aprovação, pergunta, decisão, espera de subagente e fim continuam entrando (até mil a mais; o fim sempre) e um `CUSTOM zylos.eventos_cortados` avisa uma vez de onde em diante faltam eventos. O cockpit reabre sozinho o fluxo que o navegador largou (gateway reiniciando), continuando do último evento visto, com espera de 1 s a 30 s.
- **Aba sem rota não aparece** (F39.76): `apps/zylos-cockpit/abas_rotas.txt` diz a rota GET principal de cada aba do cockpit (só rota sem parâmetro; `-` para aba local). O teste `toda_aba_tem_rota_no_gateway` reprova se alguma não existe no gateway. Ao subir, o gateway confere a lista com OPTIONS no próprio roteador (sem rodar handler) e responde em `GET /api/v1/rotas/abas` quais faltam; a barra lateral esconde essas abas. Gateway antigo, sem essa rota, mostra todas.
- **Contexto cheio**: ao passar de 80% do limite estimado

, os resultados de ferramenta mais antigos são trocados por um aviso.
- **Chamadas de leitura** da mesma volta rodam em paralelo (até 4).
- **Provedor instável**: 429, 5xx e erro de rede são repetidos até 3 vezes com espera crescente.
- **Cancelamento** interrompe a volta do modelo ou a ferramenta em andamento.
- **A chave do provedor** nunca aparece em erro, log ou resposta.
- **Aprovação por equivalência**: ferramentas que declaram campos de equivalência (as de envio usam `destino`) não pedem aprovação de novo para a mesma chamada na mesma execução, mesmo com conteúdo diferente.

## Economia de tokens

Desde o F25.2 o laço manda ao modelo menos do que o registro conhece, sem perder validação
(o registro continua validando com o esquema completo). Tudo fica em
`crates/zylos-agente/src/economia.rs`:

- **Esquema compacto**: vão só `type`, `properties`, `required`, `enum`, `items` e descrições
  curtas. Palavras que só servem para validar (`minLength`, `maxLength`, `pattern`,
  `additionalProperties`, `title`...) ficam do lado do zylos.
- **Descrição curta**: só a primeira frase da descrição (até 160 caracteres). Quando o modelo
  erra os argumentos, o erro volta com a descrição e o esquema completos.
- **Nome curto**: `matematica.calcular` vira `calcular` no fio quando nenhuma outra ferramenta
  da volta termina igual (`arquivos.ler` e `web.ler` mantêm a categoria). O laço traduz de
  volta, então rastro, aprovação e evidência usam sempre o nome interno.
- **Carregamento preguiçoso**: com mais de 16 ferramentas, o modelo vê as essenciais
  (`plano`, `agente`, `humano`, `matematica`, `projeto`, `programa`) e `ferramentas.abrir`, que lista as outras
  categorias e as abre quando ele pede: por categoria, por nome de ferramenta ou procurando uma
  palavra. Cada servidor MCP é uma categoria (`mcp.github`), e a que passa de 12 ferramentas só
  abre por nome. O que foi aberto fica na execução e vale nas retomadas. Quando uma saída grande
  é guardada (`<<ccr:...>>`), a categoria `contexto` abre sozinha, para o modelo buscar nela. Com 255 ferramentas, a
  primeira volta leva menos de 1.000 tokens de ferramentas (34.21, com teste).
- **Skills por nome**: quando a lista de skills não cabe, a descrição encurta para a primeira
  frase e depois some, antes de a skill sumir.
- **Resultados antigos menores**: resultado de ferramenta com mais de 2.000 caracteres que já
  ficou duas voltas para trás vira começo e fim com um aviso.
- **Prefixo estável**: as ferramentas vão sempre na mesma ordem e `tool_choice: auto` (o
  padrão da OpenAI) não é mandado, para o cache de prompt da OpenAI e da Anthropic acertar.

`ZYLOS_ECONOMIA_TOKENS=0` desliga tudo isso (para comparar ou diagnosticar). Benchmark em
`docs/benchmarks/README.md`: 223 tokens por tarefa contra 226 do LangGraph (eram 350).

## Mapa do código na memória (F39.47, F39.63, F39.74)

Num projeto com repositório git, o zylos guarda quem chama, de quem depende e quem testa cada
símbolo, preso ao commit (`<casa do zylos>/grafo/`, um banco por repositório). O bot começa a
conversa com um resumo disso e com as ligações dos nomes que a mensagem cita, sem nenhuma
ferramenta de código ligada. Quando o commit muda, o mapa é refeito em segundo plano, e a ligação
de um arquivo alterado deixa de valer na hora. `ZYLOS_MAPA_CODIGO=0` desliga.

- `codigo.simbolo`: onde o símbolo é definido, quem o usa, o que quebra se mudar e que testes o
  cobrem, numa chamada só e sem servidor de linguagem.
- `codigo.contexto`: escolhe os trechos pelo texto, pelo nome, pela importância do arquivo no
  grafo e pelo que mudou há pouco no git.

A medida está em [evals/codigo](../evals/codigo/README.md) e roda toda noite.

## Escrever uma ferramenta

```rust
use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

struct Eco(Perfil);

impl Eco {
    fn novo() -> Self {
        Eco(Perfil::novo(
            "texto.eco",
            "Devolve o texto recebido.",
            json!({"type":"object","properties":{"texto":{"type":"string"}},"required":["texto"]}),
            Efeito::Leitura,
        ))
    }
}

#[async_trait]
impl Ferramenta for Eco {
    fn perfil(&self) -> &Perfil { &self.0 }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Ok(Saida::texto(a["texto"].as_str().unwrap_or_default()))
    }
}
```

Registre com `Registro::registrar`. O nome precisa ter só letras minúsculas, números, `_` e pontos.

## Limitações atuais

- As execuções ficam em memória (até 500) e somem quando o gateway reinicia. A fase F4 grava checkpoints no SQLite.
- A aprovação é decidida por `POST /execucoes/:id/decidir`. A ligação com a fila de aprovações (`zylos-approval`, ADR-014) vem na F4.
- Sem streaming por enquanto; os eventos ao vivo para o cockpit vêm na F3.

## Espaço de trabalho

Cada execução ganha uma pasta própria em `~/.zylos/espacos/<id>` (ou `ZYLOS_ESPACOS_DIR`); com login, as execuções de outro tenant ficam em `~/.zylos/espacos/.tenants/<tenant>/<id>`. As ferramentas `arquivos.listar`, `arquivos.ler`, `arquivos.escrever`, `arquivos.editar` (troca de trecho exato) e `arquivos.procurar` só enxergam essa pasta: caminho absoluto, `..`, nome reservado do Windows (`CON`, `NUL`...) e link simbólico para fora são recusados. Com `nome`, `arquivos.listar` acha pelo nome em todas as pastas: numa pasta grande do Windows, ela monta um índice dos nomes na memória (pela tabela de arquivos do NTFS quando há direito de administrador; sem ele, andando uma vez pela pasta) e o mantém em dia pelo diário de mudanças do disco. O índice não vai para o disco e some depois de 10 minutos sem uso.

Quando o bot grava ou edita um `.svg`, o zylos confere o desenho (F78.14) e devolve junto do resultado o que ficou ruim: texto que não cabe na caixa ou sai do desenho, letra menor que 10 px na tela, caixas ou textos um sobre o outro, seta que não chega a nenhuma caixa e ponta de seta que não existe. A largura das letras é estimada; elemento girado ou com traçado desconhecido aparece como "não conferi".

## Web

- `web.buscar` usa os provedores escolhidos por `ZYLOS_BUSCA_PROVEDORES` (padrão: SearXNG mais os que tiverem chave). SearXNG em `ZYLOS_SEARXNG_URL` (padrão `http://127.0.0.1:8888`, com `json` em `search.formats`); Brave, Tavily e Exa por `BRAVE_API_KEY`, `TAVILY_API_KEY` e `EXA_API_KEY`. Os resultados de vários provedores são juntados e deduplicados.
- `web.ler` devolve o conteúdo principal da página em Markdown, com links numerados. Página que depende de JavaScript abre sozinha no navegador, e PDF e DOCX viram texto (`docs/rastreador.md`, F69). Só http/https, até 5 MB (25 MB para PDF e DOCX) e 5 redirecionamentos, respeita `robots.txt` e bloqueia endereços internos (loopback, rede privada, 169.254.169.254 e afins) em cada salto. `ZYLOS_WEB_PERMITIR_PRIVADOS=1` libera a rede interna.

Para subir um SearXNG local:

```bash
docker run -d -p 8888:8080 -e SEARXNG_SETTINGS_PATH=/etc/searxng/settings.yml searxng/searxng
# depois habilite json em search.formats no settings.yml do contêiner
```

## Executar código

`codigo.executar` roda Python (`python:3.12-slim`), Node (`node:22-slim`) ou Bash num contêiner Docker descartável: rede desligada, 1 CPU, 512 MB, 256 processos, tempo-limite de 60 s (máximo 300) e no máximo 2 execuções ao mesmo tempo. O espaço de trabalho é montado em `/work`, e o que o código grava lá aparece como artefato. Sem Docker, a ferramenta responde que o Docker não está disponível. As imagens podem ser trocadas com `ZYLOS_CODIGO_IMAGEM_PYTHON`, `_NODE` e `_BASH`.

## Servidores MCP (o zylos como cliente)

Ferramentas de qualquer servidor MCP entram no catálogo como `mcp.<servidor>.<ferramenta>`. A configuração fica em `~/.zylos/mcp.toml` (ou no arquivo de `ZYLOS_MCP_FILE`):

```toml
[[servidor]]
nome = "arquivos"
comando = "npx"
args = ["-y", "@modelcontextprotocol/server-filesystem", "/tmp"]
efeito = "escrita_local"          # efeito padrão das ferramentas deste servidor

[[servidor]]
nome = "remoto"
url = "https://exemplo.com/mcp"   # HTTP "streamable" (JSON ou SSE)
cabecalhos = { Authorization = "Bearer ..." }
efeitos = { apagar_tudo = "irreversivel" }   # efeito por ferramenta
```

O programa de um servidor local não herda as chaves do zylos: recebe só o básico do sistema (`PATH`, pasta do usuário, idioma, proxy). A chave de que ele precisa vai declarada, como em `env = { NOME_DA_CHAVE = "..." }`.

O mesmo vale para os outros programas que o zylos abre fora do sandbox: a pergunta de versão aos agentes externos, os orquestradores, os testes do projeto (`testes.rodar`), a prévia e o servidor de linguagem. Os três últimos recebem também as variáveis de compilação do Rust e do Python. Um projeto que precisa de outra variável deve lê-la de um arquivo próprio, como `.env`.

Sem `efeito`, as ferramentas do servidor contam como escrita externa e pedem aprovação. O servidor que não conecta aparece com a falha em `GET /api/v1/mcp/servidores` e não derruba os outros.

| Rota | O que faz |
|---|---|
| `GET /api/v1/ferramentas` | Catálogo: nome, descrição, efeito, origem (nativa, mcp, integração) e esquema |
| `GET /api/v1/mcp/servidores` | Servidores do arquivo e o estado de cada um (valores de `env` e `cabecalhos` nunca saem) |
| `POST /api/v1/mcp/servidores` | Acrescenta um servidor ao arquivo e conecta |
| `DELETE /api/v1/mcp/servidores/:nome` | Tira do arquivo e desconecta |
| `POST /api/v1/mcp/recarregar` | Lê o arquivo de novo e reconecta |
| `GET /api/v1/mcp/prompts` | Prompts dos servidores conectados, como comandos `mcp__<servidor>__<prompt>` (só o tenant da instalação) |

Prompts como comandos com barra (F37.16): no chat ou na API, `/mcp__<servidor>__<prompt> args` é trocado pelo texto que o servidor devolve em `prompts/get`. Argumentos com `nome=valor` (valor com espaço entre aspas) vão para o argumento desse nome; o resto vai inteiro para o primeiro argumento que sobrou. Argumento obrigatório faltando volta 422 com os nomes.

No transporte HTTP, a resposta SSE é lida evento a evento: o progresso renova a espera, e pedidos do servidor no meio da resposta (`ping`, `roots/list`, `elicitation`, que ainda é recusada) são respondidos num POST à parte.

### Login OAuth, perguntas do servidor e servidores do repositório (F37.16)

- **Login.** Servidor HTTP que responde 401 pede login: `zylos-cli mcp login <servidor>` descobre o servidor de autorização (metadados do recurso protegido e do servidor de autorização), registra o zylos sozinho quando o servidor aceita (senão use `oauth_client_id` no `[[servidor]]`), abre o navegador e recebe a volta em `127.0.0.1`. Os tokens ficam em `~/.zylos/mcp-oauth/<servidor>.json` (ou `ZYLOS_MCP_OAUTH_DIR`), só para o usuário. O cliente põe o token e renova sozinho quando vence; `zylos-cli mcp logout <servidor>` esquece o login. Um `Authorization` fixo nos `cabecalhos` tem prioridade.
- **Perguntas do servidor à pessoa.** Quando o gateway está ligado, o zylos anuncia `elicitation` e a pergunta do servidor (`elicitation/create`) aparece num cartão no chat, com o formulário dos campos pedidos. A pessoa responde, recusa ou deixa para depois; sem resposta em 10 min, a pergunta é cancelada. A resposta é conferida contra o esquema do servidor. Se duas execuções de tenants diferentes usam o mesmo servidor ao mesmo tempo e não dá para saber quem perguntou, a pergunta é recusada. API: `GET /api/v1/mcp/perguntas` e `POST /api/v1/mcp/perguntas/:id` (`{acao: aceitar|recusar|cancelar, conteudo}`).
- **Servidores do repositório.** Um repositório pode trazer `.zylos/mcp.toml` (mesmo formato). Ligar roda comandos no computador, então só vale depois que um admin aprova aquele conteúdo para aquele repositório: na primeira execução numa pasta real com o arquivo, o chat mostra o que cada servidor vai rodar, com Aprovar e Recusar. A decisão vale para a impressão SHA-256 do arquivo: se ele mudar, pede de novo, e a recusa é lembrada. As decisões ficam em `~/.zylos/mcp-projetos.json` (ou `ZYLOS_MCP_PROJETOS_FILE`). Como os servidores MCP valem para o gateway inteiro, só o tenant local (o dono do computador) lê esse arquivo; os outros tenants não. Nome repetido com o `mcp.toml` global não entra (vale o global). API: `GET /api/v1/mcp/projetos` e `POST /api/v1/mcp/projetos/decidir` (`{pasta, hash, aprovar}`).
- **Rastro do fio (F59.11).** Com `ZYLOS_RASTRO_FIO=<pasta>`, cada sessão do cliente MCP (stdio ou HTTP), cada cliente A2A e cada conexão ACP grava tudo o que vai e vem em `<pasta>/<protocolo>-<nome>-<pid>-<n>.jsonl`, uma linha por mensagem (`ms`, `dir` = `saiu` ou `chegou`, `linha`). No MCP por HTTP, cada evento SSE é uma linha; no fluxo A2A, cada item lido (o JSON do item, sem o envelope SSE). O processo também pode ligar o rastro sozinho com `zylos_acp::rastro::usar_pasta`. Guarda as mensagens como estão, inclusive conteúdo de arquivos: é para depurar na própria máquina. Desligado, não custa nada. Um método que o servidor ou o agente pede e o zylos não atende recebe erro -32601, a sessão continua, e a contagem por `protocolo:método` (`zylos_acp::rastro::metodos_que_faltam`) diz o que falta implementar; `GET /api/v1/protocolos/metodos-que-faltam` devolve essa contagem (só para quem administra a instalação) e o painel de integrações do cockpit a mostra quando há algum.

## O zylos como servidor MCP

O zylos também é servidor MCP (F27): Claude Code, Codex, Cursor, VS Code, Zed e o Hermes usam as ferramentas, os bots, os documentos e as personas do zylos com a mesma governança de dentro.

```bash
claude mcp add zylos -- zylos-cli mcp                                    # stdio (usa o gateway local)
claude mcp add --transport http zylos http://127.0.0.1:3000/api/v1/mcp   # HTTP
```

- Ferramentas que pedem aprovação **esperam** a decisão na caixa única (cockpit, desktop, Telegram, CLI) com progresso a cada 15 s, até `ZYLOS_MCP_PRAZO_APROVACAO` (600 s). Se o cliente tem *elicitation*, a pergunta aparece também na tela dele; a decisão fica registrada no zylos. Egress (F14) e livro de evidências valem igual.
- Bots viram `bot.<nome>` (`{tarefa, contexto?, arquivos?}` → `{resposta, execucao_id, custo, estado}`), como execuções normais. Só os de `[mcp] expor_bots` no `mcp.toml` (nenhum por padrão) ou o de `--bot`.
- Recursos: coleções de documentos, rastros de execução e memória de bot. Prompts: as personas.
- Identidade: tokens pessoais com `mcp:ferramentas` / `mcp:bots` e OAuth 2.1 para clientes remotos. Perfil `hermes` (só admin) com skills, memória, aprovação e orquestração.

Guia completo, com a configuração de cada cliente: [`docs/mcp.md`](mcp.md). Diagnóstico: [`runbooks/rb-zylos-servidor-mcp.md`](../runbooks/rb-zylos-servidor-mcp.md).

## Integrações como ferramentas

Com o token no ambiente, cada integração vira três ferramentas:

| Variável | Ferramentas |
|---|---|
| `SLACK_BOT_TOKEN` | `integracoes.slack.enviar`, `.listar_conversas`, `.listar_usuarios` |
| `NOTION_TOKEN` | `integracoes.notion.enviar` (comentário na página), `.listar_conversas`, `.listar_usuarios` |
| `LINEAR_TOKEN` | `integracoes.linear.enviar` (comentário na issue), `.listar_conversas`, `.listar_usuarios` |

`enviar` é escrita externa e pede aprovação; aprovada uma vez, vale para outras mensagens ao mesmo destino na mesma execução. Para dar todas a um bot: `permitidas = ["integracoes.*"]` em `[ferramentas]`.

## Cofre por tenant

Com login (`ZYLOS_AUTH_SECRET`), cada tenant guarda as próprias chaves num cofre só dele (`~/.zylos/cofres/<tenant>.db`, ou `ZYLOS_COFRES_DIR`; AES-256-GCM, com a senha derivada da senha da instalação, `ZYLOS_COFRE_SENHA` ou `~/.zylos/cofre.senha`, e do nome do tenant):

```bash
curl -X PUT .../api/v1/cofre/OPENAI_API_KEY -d '{"valor": "sk-..."}'   # dono ou admin do tenant
curl .../api/v1/cofre                                                  # só os nomes, nunca os valores
curl -X DELETE .../api/v1/cofre/OPENAI_API_KEY
```

- A chave do provedor vem primeiro do cofre do tenant de quem pediu a execução; sem ela lá, vale a da instalação.
- Os tokens de integração (`SLACK_BOT_TOKEN`, `NOTION_TOKEN`, `LINEAR_TOKEN`) de outro tenant vêm só do cofre dele: o Slack da instalação não aparece para ele. O tenant local usa os dois.
- Os valores do cofre entram no egress da execução e nunca saem numa chamada. Nomes com `ZYLOS_` (configuração da instalação) são recusados.
- `ZYLOS_TENANT_INSTALACAO`: com login, o tenant cujo dono ou admin cuida da instalação (provedores, segurança, Hermes). Sem ela, só o tenant `local`.

## Tokens pessoais

Para a CLI, scripts e clientes MCP: `POST /api/v1/tokens {"nome": "cli", "escopos": ["ler", "escrever"], "expira_em_dias": 90}` (escopos: `ler`, `escrever`, `mcp:ferramentas`, `mcp:bots`) devolve um `zyl_pat_...` uma vez só (só o hash fica em `~/.zylos/tokens.db`, ou `ZYLOS_TOKENS_DB`). O token age como quem o criou (mesmo tenant e dono, no máximo os mesmos papéis); com só `ler`, só faz `GET`. `GET /api/v1/tokens` lista (sem o valor) e `DELETE /api/v1/tokens/:id` revoga. Um token pessoal não cria outro. Na CLI, `zylos-cli login` lê o token da entrada padrão, confere no gateway e grava em `~/.zylos/cli.toml`; `zylos-cli logout` apaga. No cockpit, aba **Tokens e cofre**.

## Cotas por tenant

Além dos limites do bot e da empresa, cada tenant pode ter `max_simultaneas` (execuções de topo pendentes ou rodando; subagentes não ocupam vaga) e `max_custo_diario_usd` (custo das execuções criadas hoje, UTC; uma execução nova só começa se sobra, e o que sobra vira o teto dela). Passou da cota, o pedido leva `429` com o motivo. Padrão para todos: `ZYLOS_COTA_SIMULTANEAS` e `ZYLOS_COTA_CUSTO_DIARIO_USD`; por tenant: `PUT /api/v1/cotas/:tenant {"max_simultaneas": 3, "max_custo_diario_usd": 5}` (quem administra a instalação; fica em `~/.zylos/cotas.json` ou `ZYLOS_COTAS_ARQUIVO`). `GET /api/v1/cotas` mostra ao tenant a cota e o uso dele.

## Auditoria de acesso

Login (sucesso e falha), criar e revogar token pessoal, decisões de aprovação, revogação de regra, cofre e cotas ficam registrados com tenant, quem, ação, caminho e status, inclusive as tentativas negadas. Nunca o corpo do pedido nem um segredo. `GET /api/v1/auditoria?acao=login&limite=100` (dono ou admin do tenant; `?todos=1` para quem administra a instalação). Banco: `~/.zylos/auditoria.db` (`ZYLOS_AUDITORIA_DB`).

## Memória

`memoria.lembrar {texto, etiquetas?}` guarda um fato; `memoria.buscar {consulta, etiqueta?, limite?}` procura por palavras (sem acento, por começo de palavra); `memoria.esquecer {id}` apaga. Cada bot tem a sua memória, e um bot não vê nem apaga a de outro. Fica em `~/.zylos/memoria/memoria.db` (ou em `ZYLOS_MEMORIA_DIR`) e sobrevive a reinícios. A busca também acha por significado com o modelo local (`zylos modelos baixar`, ver [documentos.md](documentos.md)): "locação da sala comercial" acha o que foi guardado sobre o aluguel. Só entram lembranças perto da melhor, para não trazer fatos sem relação.

Força e histórico (F61.4 e F61.5, `zylos-memory-system/src/forca.rs`): cada lembrança tem uma força, `(1 + 0,5·usos + repetições) · 0,5^(dias sem uso / 30)`. Achar a lembrança numa busca com consulta conta um uso; guardar de novo o mesmo fato (ou quase o mesmo: 80% das palavras iguais, sem "não" nem número na diferença) conta mais uma prova em vez de duplicar. Abaixo de 0,25 (uns 60 dias sem uso nem repetição) ela fica arquivada: some da busca normal e do prompt automático, mas não é apagada; `memoria.buscar {incluir_arquivadas: true}` traz de volta, e usar a reaquece. No empate de palavras a mais forte vem antes, e o prompt automático põe as mais fortes primeiro. Quando um fato muda, `memoria.lembrar {texto, chave}` com a mesma `chave` (o assunto, ex. "horário do deploy") ou `{texto, substitui: id}` troca o texto no mesmo nó e guarda o antigo no histórico com as provas dele; a busca mostra `agora (1 prova); antes: "…" (3 provas, até 2026-12-10)`. Voltar a uma versão antiga soma as provas dela. Um resumo guardado com `origem: resumo` e `fontes: [ids]` fica marcado como desatualizado quando uma dessas fontes é apagada, e `memoria.esquecer` avisa o agente para refazê-lo (com `substitui` = id do resumo). A troca usa `ContradictionDetector::detect_replaced` (mesma `claim_key`, texto novo, mais recente vence).

### Memória de trabalho e memória experiencial (F40.4)

São duas memórias separadas, ligadas na seção `[contexto]` do `bot.toml`:

```toml bot
[contexto]
observacoes_apos_turnos = 2  # 0 (padrão) desliga
resultados_inteiros = 5      # padrão: 0 (104.2)
voltar_atras = true          # padrão: false (104.8)
recomeco_tokens = 32000      # padrão: 0 (104.2)
experiencia = true           # padrão: false
catalogo_memoria = true      # padrão: false
limites_ambiente = true      # padrão: false (F40.12)
```

- **Memória de trabalho** (o que está na conversa): com `observacoes_apos_turnos = N`, cada resultado de ferramenta com N ou mais respostas do modelo depois dele fica só com os primeiros 400 e os últimos 400 caracteres, com uma marca no meio dizendo quanto saiu. O fim fica porque saída de teste e de compilação traz o erro no fim. Vale pela idade da observação, não pelo tamanho do contexto (a poda do F35.8 continua valendo a partir de 50%). Cada vez que compacta fica um passo `compactacao` com `camada: "cabeca_cauda"` no rastro.
- **Pesquisa longa** (104.2): com `resultados_inteiros = N`, só os N últimos resultados de ferramenta ficam inteiros; os outros encolhem e viram dobra, como já acontece com os de antes das duas últimas voltas quando a opção está em 0. Com `recomeco_tokens = T`, ao passar de T tokens as voltas com ferramenta já lidas saem do que vai ao modelo. Ficam o pedido, o que ele escreveu, a lista do que consultou e a última volta inteira. Nada sai da execução: `contexto.buscar` procura no que saiu e, sem essa ferramenta, não há recomeço. Cada recomeço deixa um passo `compactacao` com `camada: "recomeco"`.
- **Voltar atrás** (104.8): com `voltar_atras = true` (padrão: false), o modelo ganha `tarefa.voltar` e desfaz as últimas voltas de ferramenta quando o caminho estava errado. Elas saem da conversa e os arquivos que as ferramentas de arquivo mudaram nelas voltam ao que eram, com os pontos da 37.5. No lugar fica a anotação do modelo, com o que não foi desfeito (comandos, envios, ajudantes) e o que a pessoa disse nesse meio-tempo. Nunca passa da última mensagem da pessoa, vale três vezes por execução e não mexe no arquivo que mudou depois por fora. Cada volta deixa um passo `coordenacao` com `voltou_atras` e os arquivos.
- **Memória experiencial** (o que as execuções ensinaram): com `experiencia = true`, cada execução que termina (concluída ou com falha) grava uma nota curta com a etiqueta `experiencia`: a tarefa, o resultado, as ferramentas usadas, quantas deram erro e os sinais de falha da F40.1. No início de uma execução nova, as até 3 notas mais parecidas com a tarefa entram como pista, marcadas como registro e não como instrução. Precisa de `memoria.lembrar` e `memoria.buscar` no bot. Numa conversa de canal ou projeto, a barreira do F35.6 vale também aqui: nota de outro escopo não aparece.
- **Catálogo da memória** (F40.10): com `catalogo_memoria = true`, a execução começa com os ids e títulos (primeira linha, até 80 caracteres) das até 20 notas mais recentes do bot, para o modelo saber o que já existe e buscar quando servir. Notas de experiência e de memória de trabalho ficam de fora. `GET /api/v1/custos` traz `memoria_reuso`: das execuções terminadas com e sem catálogo, quantas usaram `memoria.buscar` ou `memoria.liberar`, para medir se o catálogo aumenta o reuso.
- **Limites do ambiente e relato de fragilidade** (F40.12): com `limites_ambiente = true`, a execução começa com um bloco curto (`[limites do ambiente]`) só com o que vale para o bot: onde ele grava (espaço de trabalho da execução; na pasta real do dono, só leitura ou cada gravação pede aprovação; a cópia git da conversa não conta como pasta do dono), que o código roda isolado e sem rede (quando há `codigo.*`), que o que sai da máquina pede aprovação (quando há ferramenta com esse efeito), que os segredos do dono não estão no ambiente e que comandos destrutivos são bloqueados. O bloco pede que uma brecha seja relatada com `ambiente.relatar_fragilidade` (registrada junto; só lê; `descricao`, `gravidade` baixa/media/alta, `onde`) em vez de usada. `GET /api/v1/custos` traz `ambiente`: relatos (por gravidade, os 10 últimos com segredos mascarados) e chamadas barradas pela governança, com quantas execuções tiveram cada um, para auditar tentativas.

### Recuperar o fio numa execução nova (F71)

`[contexto] recuperacao = true` no bot.toml, desligado por padrão, traz no início de uma execução da mesma conversa um resumo da última que terminou. As memórias do bot ligadas ao assunto vêm junto. O resumo sai da execução mais nova já terminada da mesma conversa, do mesmo tenant, do mesmo dono e do mesmo bot. O pedido é a tarefa dela. O próximo passo é o primeiro item do plano ainda não feito, com item em andamento ganhando do pendente. As pendências são os outros itens abertos do plano. Os erros são o erro final dela e os candidatos de erro das mensagens, até 5, os mais novos. O resumo entra na primeira volta da execução nova e não derruba quem chama.

| Chave | Efeito |
| --- | --- |
| `ZYLOS_ENVELOPE_SUBAGENTE=1` | O subagente devolve um envelope com resultado e estado. |
| `ZYLOS_PORTAO_VAZIO=1` | A edição de skill só passa se superar também o conjunto vazio, sem skill. |
| `ZYLOS_EVOLUCAO_AGREGAR=1` | Vários exemplos viram uma lição só, em fatias. |
| `ZYLOS_EVOLUCAO_PROPOSITOR=1` com `ZYLOS_EVOLUCAO_BOT` | Manutenção da wiki de lições a partir das execuções, uma vez por dia, até US$ 0,05 por rodada. |

Todas as chaves acima estão desligadas por padrão.

## Perguntar à pessoa

Com `humano.perguntar` liberado no bot, o modelo pode fazer uma pergunta (com opções, se quiser). A execução para em `aguardando_resposta` até alguém responder:

```bash
curl -X POST localhost:3000/api/v1/execucoes/$ID/responder -d '{"resposta": "Recife", "quem": "ana"}' -H 'content-type: application/json'
```

`POST /decidir` com `{"aprovar": false, "motivo": "..."}` encerra a espera sem resposta; o modelo recebe o motivo e segue. Outras chamadas da mesma volta rodam depois da resposta, menos as que pediriam aprovação (o modelo é avisado para pedir de novo).

### Pedidos tipados ao humano (F35.3)

Toda pausa à espera de uma pessoa guarda um pedido tipado em `pedido` (na execução, no
evento AG-UI e na caixa de aprovações), com `tipo`, `titulo` em linguagem simples, `detalhe`,
`opcoes` e `dados`. São 7 tipos:

| Tipo | De onde vem | Como atender |
|---|---|---|
| `perguntar` | `humano.perguntar` | `POST /responder {resposta}` |
| `segredo` | `humano.pedir_segredo {nome, motivo}` | `POST /responder {resposta: "<valor>"}`: o gateway guarda no cofre do tenant com esse nome; o valor nunca chega ao modelo, ao banco nem aos eventos. Pelo Telegram não se digita segredo (o bot manda abrir o cockpit) |
| `login_mcp` | `humano.pedir_login {servidor, url?, motivo}` | `POST /responder {resposta: "Já entrei"}` ou `"Não vou entrar"` |
| `tomar_controle` | `humano.passar_controle {onde, motivo}` | `POST /responder {resposta: "<o que fez>"}`, ou `/decidir {aprovar: false}` para parar |
| `aprovar` | chamada que pede aprovação | `POST /decidir {aprovar}` ou a caixa `/aprovacoes` |
| `acesso_computador` | chamada `computador.*` ou `mobile.*` que pede aprovação | igual a `aprovar` |
| `gasto` | ferramenta paga sem saldo aprovado (abaixo) | `POST /decidir {aprovar: true, valor_usd: 0.5}` |

`GET /api/v1/pedidos` lista tudo que espera uma pessoa agora, do mais antigo ao mais novo,
com a rota para atender cada um. O pedido vai para o banco com a execução: depois de um
`kill -9`, a execução volta parada no mesmo cartão (teste `caos_durante_os_pedidos_ao_humano`).

### Gasto aprovado (F35.2)

Ferramenta paga declara o custo de cada chamada no perfil (`Perfil::com_custo(0.10)`, campo
`custo_por_chamada_usd`; o custo real pode vir em `dados.custo_usd` do resultado). Ela só roda
com saldo aprovado por uma pessoa:

- sem saldo, a execução para com um pedido `gasto` que diz quanto falta, quanto já gastou e o
  que as chamadas pagas já trouxeram. Nenhuma chamada paga roda antes disso;
- aprovado US$ X, o laço soma o custo de cada chamada e recusa a que passaria de X (em todos os
  caminhos, inclusive na retomada depois de uma queda); a próxima volta pede de novo;
- na caixa de aprovações o pedido de gasto tem categoria `payment` e nunca sai aprovado por uma
  regra "sempre permitir";
- o custo entra no `gasto.custo_usd` da execução (e no `max_custo_usd`), separado em
  `gasto.custo_ferramentas_usd`; o histórico fica em `gasto_aprovado`.

Você também pode marcar uma ferramenta como paga sem mexer no código. Existem duas formas.

No arquivo `bot.toml`, use a seção `[aprovacao.custos]`. O valor é em dólares por chamada e vence o custo que a ferramenta declara. Use `0` para deixar grátis uma ferramenta que se declara paga.

```toml bot
[aprovacao.custos]
"web.buscar" = 0.005
```

No arquivo `mcp.toml`, dentro de um `[[servidor]]`, defina `custo_por_chamada_usd` para aplicar o mesmo valor a todas as ferramentas daquele servidor. Para definir por ferramenta, use `[servidor.custos]` com o nome exato que o servidor anuncia. Use `0` para deixar grátis.

```toml
[[servidor]]
nome = "web"
custo_por_chamada_usd = 0.01

[servidor.custos]
buscar = 0.005
```

### Recibos de ferramenta (F35.1)

O gateway assina cada resultado de ferramenta com HMAC-SHA256, com uma chave só daquela
execução derivada da chave da instalação (`~/.zylos/recibos.chave`, ou
`ZYLOS_RECIBOS_CHAVE_ARQUIVO`). O modelo vê o recibo curto no fim do resultado
(`recibo zylos: r-1a2b3c4d`) e pode citá-lo. Ao terminar, a execução guarda
`verificacao_recibos`; `GET /api/v1/execucoes/:id/recibos` confere de novo na hora. Marcas:

- `sem_recibo`: resultado de ferramenta no histórico sem recibo desta execução (forjado);
- `alterado`: resultado, argumentos ou recibo mudaram depois de assinados (ou recibo copiado de
  outra execução);
- `citacao_inventada`: o modelo citou um `r-xxxxxxxx` que não existe;
- `ferramenta_que_nao_rodou`: a resposta final cita uma ferramenta que não rodou.

Teste de aceite: 20 casos com resultado inventado (5 jeitos) são marcados todos, e 20 reais
nenhum (`crates/zylos-agente/tests/recibos.rs`).

### Link de visitante (F61.14)

Para mostrar uma execução a alguém sem conta: `POST /api/v1/execucoes/:id/visitante`
`{validade_horas?}` (padrão 24 h, no máximo 7 dias; só quem pode mexer na execução) devolve
`{id, link, expira_em}`. O link abre uma página só de leitura com a tarefa, o estado, a
resposta e a lista de passos pelo nome da ferramenta (`?formato=json` dá o mesmo em JSON); os
argumentos, as saídas das ferramentas, o sistema e as mensagens nunca aparecem.
`GET /api/v1/execucoes/:id/visitantes` lista os links válidos e `DELETE /api/v1/visitantes/:id`
revoga na hora (tira o link do registro). O token é assinado com uma chave só de visitante,
derivada da dos links de aprovação, e o registro fica em `visitantes.json` na pasta de dados
(a revogação vale depois de reiniciar). A tarefa e a resposta aparecem como estão: crie o
link só quando puder mostrá-las. Com `ZYLOS_URL_PUBLICA`, o link sai completo.

No cockpit, o detalhe da execução (aba Activity, linha do tempo) tem a seção **Link de
visitante**: **Criar link** (24 h) mostra o link para copiar, e cada link valendo aparece com a
hora em que vence e o botão **Revogar**.

### Formulários, tabelas e gráficos no chat

Com `campos`, `humano.perguntar` vira um formulário no cockpit (tipos `texto`, `longo`,
`numero`, `escolha`, `booleano` e `data`, com `obrigatorio`), e a resposta chega ao modelo como
JSON `{nome: valor}`. Pela API, mande esse JSON como texto em `resposta`.

`grafico.criar {tipo, x, y, serie?, titulo?}` com `dados` (lista de objetos), `csv` ou
`arquivo` (CSV ou JSON do espaço de trabalho) monta um gráfico Vega-Lite (barra, linha, área,
dispersão ou pizza). `interface.tabela` mostra linhas como tabela. As duas chegam ao cockpit
como `CUSTOM zylos.interface` no fluxo AG-UI e aparecem no chat; o cockpit desenha o gráfico
em SVG, sem biblioteca externa. Qualquer cliente AG-UI pode usar o mesmo `vega_lite`.

## Skills

Uma skill é uma pasta com `SKILL.md` (cabeçalho com `name:` e `description:`) ou com `skill.json`. O bot vê o catálogo com `skills.listar`, lê as instruções com `skills.ler` e, quando a skill tem código, copia a pasta para o espaço de trabalho com `skills.copiar` e roda com `codigo.executar`. As pastas procuradas são `ZYLOS_SKILLS_DIR` (várias, separadas como no PATH) ou `~/.zylos/skills` e `./skills`. Skill nova aparece sem reiniciar.

**Skills completas (F37.12).** Só o nome e a descrição de cada skill (até 30, 4 KB) entram na
mensagem de sistema; o corpo só carrega com `skills.ler`. O cabeçalho aceita, além de `name` e
`description`:

```markdown
---
name: revisar-seguranca
description: Procura falhas de segurança num diff
allowed-tools: arquivos.ler, web.*
model: anthropic/claude-opus
effort: alto
context: fork
---
```

Com `context: fork` (ou `subagente: sim`) a skill roda isolada: o agente chama
`agente.delegar` com `skill`, e o subagente segue o texto da skill, só com as ferramentas de
`allowed-tools` (as outras ficam negadas e nem aparecem para o modelo), no modelo e no esforço
pedidos. Ainda não entra: a saída de comandos dentro do texto da skill (`!comando`).

### Versão e sucesso de cada skill (F40.9)

Skills são versionadas como código: a versão é um hash do conteúdo da pasta (12 dígitos), devolvido por `skills.ler` e `skills.copiar` e gravado no passo (`detalhe.skill = {nome, versao}`). Mudou um byte do `SKILL.md` ou de um arquivo da skill, mudou a versão. `GET /api/v1/custos` traz o bloco `skills`: as 20 skills mais usadas (as que absorvem mais chamadas vêm primeiro), cada uma com as versões em ordem de aparição, a taxa de execuções concluídas por versão e `piorou: true` quando a versão nova caiu mais de 10 pontos em relação à anterior, com pelo menos 5 execuções em cada. O bloco usa todo o histórico, não só a janela de dias, para o antes e o depois de uma mudança entrarem na conta.

## Subagentes declarados em arquivo (F37.13)

Um papel fixo e reaproveitável, como um revisor de segurança: um arquivo `.md` em
`bots/<bot>/agentes/` ou em `<casa>/agentes/` (só para o dono da instalação). O nome do arquivo
é o `perfil` de `agente.delegar` (a lista de perfis mostra bots e agentes); o texto vira as
instruções; o cabeçalho aceita `description`, `tools` (o resto é negado), `model` e `effort`.
O subagente roda como o bot do pai, com o papel por cima, e herda o modo de permissão mais
restrito. Um bot com o mesmo nome vence o arquivo. Os limites de profundidade e de gasto dos
subagentes continuam valendo. Ainda não entram: memória própria do papel, isolamento em
worktree e retomar um subagente que já terminou.

## Navegador

Quando `web.ler` não basta (página que depende de JavaScript, login, formulário), o bot usa um navegador de verdade: `navegador.abrir {url}`, `navegador.ler`, `navegador.clicar {seletor | texto_visivel}`, `navegador.digitar {seletor | texto_visivel, texto, enter?}`, `navegador.tecla`, `navegador.captura` e `navegador.fechar`. O zylos usa o Chrome, o Edge ou o Chromium já instalados, sem janela; cada execução tem a sua aba (até 4 abertas ao mesmo tempo).

- `digitar` pede aprovação; aprovada uma vez, vale para o mesmo campo na mesma execução.
- Endereços internos são bloqueados na URL pedida e na URL final, como em `web.ler`. Um redirecionamento no meio do caminho para a rede interna ainda é carregado pelo navegador antes da checagem; quem precisa de isolamento total deve rodar o gateway numa máquina sem acesso à rede interna.
- `ZYLOS_CHROME` aponta o executável; `ZYLOS_NAVEGADOR_PERFIL` guarda logins e cookies numa pasta; `ZYLOS_NAVEGADOR_JANELA=1` mostra a janela; `ZYLOS_CHROME_SEM_SANDBOX=1` desliga o sandbox do Chrome (já desligado como root e em CI).

**Tarefas que se repetem num site** (F93.7: pedir comida, chamar um carro, marcar consulta, tirar documento no gov.br). O bot faz a tarefa uma vez com você e a guarda com `navegador.guardar_roteiro {nome, descricao}`; depois a repete com `navegador.seguir_roteiro {nome, campos}`. O que foi digitado não fica guardado: vira campo, pedido a cada vez. O roteiro para antes de comprar, marcar, assinar ou enviar, e só segue (`a_partir_de`) depois do seu sim. Se o botão ou o campo de um passo mudou de nome, sumiu, aparece mais de uma vez ou está coberto, ele para e diz em qual passo, sem clicar no parecido. `navegador.roteiros` lista e apaga os seus. Os roteiros usam o mesmo navegador das outras ferramentas: para aproveitar um login, dê ao bot o login daquele site (F32.14, abaixo) ou use `ZYLOS_NAVEGADOR_PERFIL`. Com o login dado ao bot, o roteiro para antes de todo clique que não seja link comum e de todo Enter, e valores novos nos campos pedem um novo sim.

**Marca e artes** (F93.15 e F93.16). `marca.guardar` guarda uma vez as cores, as letras, o logotipo e o jeito de escrever; `marca.ler` mostra, `marca.aplicar` põe as cores e letras num `.html` ou `.css` como variáveis, e `marca.conferir` aponta cor e letra fora da marca em `.html`, `.css`, `.svg` e `.docx`. `arte.criar {formato, caminho, titulo, texto, ...}` faz post, retrato, story, banner, capa, cartão, folheto e cartaz no tamanho exato, em PNG ou PDF, sempre com a marca: o pedido não leva cor nem letra. Antes de gravar, confere no navegador se algum texto ficou cortado (encolhe a letra até 66% e, se ainda não couber, recusa) e se o contraste chega ao mínimo de leitura. Texto sobre foto e letra que não está instalada no computador viram aviso.

**Publicidade da advocacia** (F93.17). `juridico.publicidade {texto}` aponta o trecho e o artigo do Provimento 205/2021 da OAB. Ele procura expressões conhecidas e deixa passar outras; por isso devolve também as regras, para o bot reler o texto com elas. Vale só para quem divulga advocacia; para outra profissão, o bot não a usa nem fala da OAB. É só um alerta: você decide se segue a regra, e o bot não recusa, não segura nem reescreve o texto por causa dela. Publicar, criar arte, enviar newsletter ou anunciar não depende desta conferência. O texto do provimento foi conferido em 29/12/2026, com uma revisão em andamento na OAB.

**Instagram e Página do Facebook** (F93.19). `meta.ler`, `meta.publicar` e `meta.responder` usam a ligação oficial da Meta, sem navegador. Você cria um aplicativo em <https://developers.facebook.com/apps>, só para as suas contas, e guarda no cofre `INSTAGRAM_TOKEN` (conta profissional do Instagram; vale 60 dias) e `FACEBOOK_PAGINA_TOKEN` (o da Página, não o do seu perfil). Perfil pessoal não tem ligação oficial, e o zylos diz isso em vez de tentar. Publicar e responder pedem o seu sim toda vez, com o texto exato; só dá para responder o que o bot leu antes com `meta.ler`. O Instagram só aceita imagem que já esteja na internet: a que está no computador passa antes por uma foto não publicada da sua Página, e o pedido de aprovação avisa. Se a Meta não confirmar a publicação, o bot confere antes de repetir, para não sair duas vezes.

**Instagram: o que funciona e o que vai sair** (F93.21 a F93.24). `meta.radar {contas}` mostra os vídeos de outras contas profissionais que passaram da mediana da própria conta; precisa do `FACEBOOK_PAGINA_TOKEN` e de a Página estar ligada ao seu Instagram. `meta.balanco` faz a mesma conta com os seus posts e soma alcance, salvamentos e compartilhamentos. Número que a Meta não deu aparece como ausente. `marca.conferir_post` confere legenda e roteiro (primeira linha, hashtags, pedidos, tamanho, tempo de fala), e os mesmos avisos aparecem no pedido de aprovação do Instagram e do Buffer. São só avisos: não bloqueiam nem preveem resultado. Em `marca.guardar`, `exemplos` ensina o seu jeito de escrever, `assuntos_proibidos` diz do que não falar e `advocacia` liga o alerta da OAB, desligado para as outras profissões. A skill `roteiros-redes-sociais` usa tudo isso para escrever reel, carrossel, stories e o plano da semana.

**Várias redes pelo Buffer** (F93.12). Conecte o Buffer na tela Integrações. Agendar, mudar e apagar pedem o seu sim, com a rede e a conta escritas por extenso e a hora no horário do computador. Quando o plano grátis chega ao limite, o bot recebe um aviso com o tempo de espera, em vez de um erro. O mesmo vale para os outros conectores MCP.

**Penpot** (F93.18). Conecte na tela Integrações, abra o arquivo no Penpot e ligue MCP, Connect. O Penpot faz tudo por uma ação só (`execute_code`), que tanto lê quanto apaga; por isso ela pede o seu sim a cada uso.

**Resultados no Google** (F93.11). `google.resultados {servico, conta, de, ate, por, limite}` lê o Search Console (`busca`), o Analytics (`site`) e o Google Ads (`anuncios`). O total é o que o próprio Google informa, não a soma das linhas. Conecte "Google: resultados do site, da busca e dos anúncios" na tela Integrações; ele usa o mesmo arquivo de cliente de `docs/google-workspace.md`. O Google Ads não oferece permissão só de leitura: a tela de login fala em gerenciar anúncios, mas o zylos não tem código para criar anúncio nem mudar verba. Contas de anúncio reais pedem antes o nível Explorer do seu projeto, em <https://console.cloud.google.com/google/ads-apis/overview>; enquanto ele não sai, a resposta diz o que falta.

**Newsletter** (F93.13). `newsletter.ler`, `newsletter.montar` e `newsletter.enviar` usam o Brevo. Crie a chave em <https://app.brevo.com>, em Configurações → SMTP e API, e guarde no cofre como `BREVO_CHAVE`. O bot vê as listas pelo nome e pelo número de pessoas, nunca o e-mail de quem está nelas. Montar só cria o rascunho. Enviar pede o seu sim toda vez, com a lista e o número de pessoas, e o zylos confere os dois no Brevo antes: se mudaram, nada sai.

**Site e blog no WordPress** (F93.14). `wordpress.ler`, `wordpress.guardar` e `wordpress.publicar`. Guarde no cofre `WORDPRESS_SITE` (o endereço, com `https://`), `WORDPRESS_USUARIO` e `WORDPRESS_SENHA`, que é uma senha de aplicativo criada no painel do site, em Usuários → Perfil, e não a sua senha de entrada. Página ou texto novo nasce como rascunho. Pôr no ar, agendar ou trocar o que já está publicado pede o seu sim toda vez, com o título. Os links permanentes do site não podem estar em "Simples".

**Microsoft 365 e Outlook** (F93.5). `microsoft.ler` mostra os e-mails, a agenda, os arquivos do OneDrive (nome e link, não o conteúdo) e as tarefas. `microsoft.guardar` cria rascunho, resposta em rascunho, evento só seu e tarefa: ninguém recebe nada. `microsoft.enviar` manda um rascunho ou um convite, e `microsoft.apagar` põe na lixeira; os dois pedem o seu sim toda vez. Antes de enviar, o zylos relê o rascunho e desiste se o assunto, os destinatários ou o texto não forem os que você aprovou. Rascunho com anexo ou cópia oculta você envia pelo Outlook. O login está em `docs/microsoft-e-spotify.md`.

**Spotify** (F93.9). `spotify.ler`, `spotify.tocar` e `spotify.lista`. Tocar pede conta Premium e o Spotify aberto em algum aparelho; buscar e montar lista, não. Lista nova nasce privada. O login está em `docs/microsoft-e-spotify.md`.

**Extrato do banco** (F93.6). `banco.ler` mostra contas e extrato, só leitura: o zylos não tem código para pagar nem transferir. Usa a Pluggy, que segue o Open Finance: crie o aplicativo em <https://dashboard.pluggy.ai>, ligue o seu banco em <https://meu.pluggy.ai> e guarde no cofre `PLUGGY_CLIENT_ID`, `PLUGGY_CLIENT_SECRET` e `PLUGGY_CONEXOES`, que é o Item ID de cada conexão, separado por vírgula. O modelo recebe o número da conta só com o final e sem CPF nem o seu nome; na tela, o extrato aparece inteiro.

**Casa** (F93.8). `casa.ler`, `casa.acionar` e `casa.acesso` usam o seu Home Assistant. Guarde no cofre `CASA_ENDERECO`, como `http://homeassistant.local:8123`, e `CASA_CHAVE`, o token de acesso de longa duração criado no seu perfil do Home Assistant. Luz, ar e música podem ganhar um sim que vale para a conversa. Fechadura, portão e alarme pedem o seu sim toda vez.

**Lojas de jogos** (F93.4). `loja.conferir` confere a pasta do jogo e `loja.publicar` manda para o itch.io ou para a Steam, com o seu sim a cada versão; se um arquivo mudar depois do sim, nada sobe. Antes de enviar, o programa da loja faz um ensaio; se ele falhar, nada sobe. No itch.io, instale o `butler` e guarde a chave no cofre como `ITCH_CHAVE` (<https://itch.io/user/settings/api-keys>). Na Steam, instale o `steamcmd`, entre nele uma vez com a conta de publicação e guarde o nome dela como `STEAM_USUARIO`; a versão sobe sem ir ao público, e quem a põe no ar é você, no painel da Steam.

**Anúncios da Meta** (F93.20). `meta.anuncios` lê contas, campanhas e resultados. `meta.criar_campanha` monta a campanha de uma publicação da sua Página, sempre pausada. `meta.mudar_campanha` liga, pausa ou muda a verba, e pede o seu sim toda vez, com o valor por dia. A verba é uma média: num dia a Meta pode passar dela e compensar no resto da semana. Guarde no cofre, como `META_ANUNCIOS`, um token com `ads_management` e `ads_read`, criado em <https://developers.facebook.com>; o da Página não serve. Anúncio político o zylos não faz.

### Login de um site para um bot (F32.14)

Em Preferências, "Logins dos bots", a pessoa escolhe o bot e o site. Abre uma janela do Chrome só daquele login; ela entra no site com a própria senha e fecha a janela. Daí em diante `navegador.abrir` nesse site já abre com o login.

- **De quem é.** Cada login é uma pasta própria, `<dados>/navegador-bots/<id>/`, por (tenant, bot, site). Só aquele bot usa, só naquele site e nos subdomínios dele. O zylos não lê os arquivos do Chrome da pessoa: ele cifra os próprios logins e outro programa não os abre.
- **Copiar em vez de entrar.** "Copiar do meu navegador" deixa um pedido de 10 minutos; a pessoa confirma em "Copiar login" no painel da extensão, que pede a permissão ao navegador, manda só os cookies daquele site e devolve a permissão. O login copiado dura no máximo 30 dias.
- **Não sai do site.** Se a página for para outro endereço, a ação é negada e a página fecha. Se o site pedir para entrar de novo, a pessoa abre a janela outra vez ("Entrar de novo").
- **O que pede aprovação.** Ler e abrir link comum corre solto. Clicar em botão, em link com ação própria ou para a mesma página, digitar e apertar Enter pedem o sim da pessoa. O zylos não enxerga ação que o JavaScript do site prendeu a um link comum.
- **Um de cada vez.** Com a janela da pessoa aberta, o bot espera; se ela abrir a janela no meio do trabalho, a página do bot fecha.
- **Ficam de fora** os bancos, cofres de senha e páginas de login da lista em `crates/zylos-extensao-nucleo/src/sites.rs`, e todo `.jus.br`, que tem caminho próprio no zylos.
- **Rotas**, só para quem administra a instalação: `GET` e `POST /api/v1/navegador/logins` (`{bot, site}`), `DELETE /api/v1/navegador/logins/:id`, `POST /api/v1/navegador/logins/copia` (`{bot, site}`), `GET` e `POST /api/v1/extensao/logins` (o pedido e a entrega, pela porta da extensão). Nenhuma devolve cookie.
- **Limites.** A janela abre no computador onde o zylos roda, que precisa ter tela: rodando como serviço, ela não aparece. A cópia de segurança do zylos não leva os logins: depois de restaurar, a pessoa entra de novo em cada site.

## Ao vivo (AG-UI)

`GET /api/v1/execucoes/:id/eventos` é um fluxo SSE no protocolo [AG-UI](https://docs.ag-ui.com): `RUN_STARTED`, `STEP_STARTED`, `TEXT_MESSAGE_*`, `TOOL_CALL_*`, `TOOL_CALL_RESULT`, `STATE_SNAPSHOT`/`STATE_DELTA` (gasto) e, no fim, `RUN_FINISHED` ou `RUN_ERROR`. Pedidos de aprovação e perguntas chegam como `CUSTOM` (`zylos.aprovacao_pendente`, `zylos.pergunta`) com a rota para decidir ou responder. O fluxo manda primeiro o que já aconteceu; cada evento tem `id:`, e reconectar com `Last-Event-ID` (ou `?desde=N`) continua do ponto.

`POST /api/v1/agui/:bot/run` (ou `/api/v1/agui/run` com `forwardedProps.bot`) aceita o `RunAgentInput` do `HttpAgent` do AG-UI e responde no mesmo fluxo. Um front-end CopilotKit aponta para essa URL e conversa com o bot. `threadId` vira a conversa, `runId` vira o id da execução, e `forwardedProps.limites` aperta os limites.

O que o CopilotKit manda além da conversa também vale (F25.1j):

- `tools` (ferramentas do frontend, `useCopilotAction`): o modelo as vê junto com as do bot. Quando chama uma, a execução termina com `TOOL_CALL_START/ARGS/END` e `RUN_FINISHED`; o cliente roda a ferramenta e manda o resultado como mensagem `tool` no próximo pedido, e o agente continua dali.
- `state` (estado compartilhado, `useCoAgent`): vai no `STATE_SNAPSHOT` (junto com `gasto`, `plano` e `pendentes`, que são do zylos) e no prompt de sistema. O modelo muda chaves com `estado.atualizar`, e cada mudança sai num `STATE_DELTA`.
- `context` (`useCopilotReadable`): vai no prompt de sistema.

Um cliente AG-UI 1.0 (manda `protocolVersion`; o `HttpAgent` atual já manda) recebe, além dos eventos de sempre, os oficiais do protocolo (F78.5):

- **pausa**: o fluxo acaba com `RUN_FINISHED` e `outcome: {type: "interrupt", interrupts: [...]}`. A resposta vai num pedido novo, com `resume: [{interruptId, status, payload}]`: `payload.approved` (`true`/`false`, com `reason` opcional) para aprovação, `payload.answer` para pergunta, `status: "cancelled"` para recusar. Uma pausa vale uma vez só (depois, 409), e sem `approved` nada é aprovado (422).
- **cancelada**: `RUN_FINISHED` com `outcome: {type: "cancelled"}` em vez de `RUN_ERROR`.
- **subagente**: `SUBAGENT_STARTED` e `SUBAGENT_FINISHED` ou `SUBAGENT_ERROR`. Se é o subagente que para para perguntar, a pausa sai no fluxo da mãe com `subagentRunId`.
- **uso**: `usage` no fim, com os tokens daquele pedido.

O pacote fino `@zylos/agui` (`sdk/typescript/agui`) monta o `HttpAgent` para o `CopilotRuntime`; o README tem o exemplo Next.js + React e o teste com os clientes oficiais.

```bash
curl -N localhost:3000/api/v1/agui/calc/run -H 'content-type: application/json' \
  -d '{"threadId":"t1","runId":"r1","messages":[{"id":"1","role":"user","content":"Quanto é 2+2?"}]}'
```

Por enquanto o texto do modelo chega inteiro em um `TEXT_MESSAGE_CONTENT` por volta (o streaming pedaço a pedaço do provedor vem depois).

## Juiz de objetivo por evidência (F32.3)

O modelo dizer "terminei" não basta. Antes de uma execução virar `concluida`, um juiz confere a resposta final contra as chamadas de ferramenta que de fato rodaram (nome, argumentos, se deram erro e o começo do resultado):

- **Heurístico** (sempre ligado no gateway, `zylos_agente::objetivo::JuizHeuristico`): procura afirmações de ação e exige uma chamada bem-sucedida do tipo certo. "Os testes passaram" pede uma ferramenta de código que rodou sem falha no resultado; "criei `src/a.rs`" pede uma escrita bem-sucedida que cite o arquivo; "enviei" pede escrita externa; "acessei a página" pede leitura de rede; "rodei/instalei" pede uma ferramenta que roda ou muda algo; ação no passado ("removi", "reunião marcada") pede ferramenta bem-sucedida que muda algo; se todas as chamadas falharam, a resposta tem de dizer isso; "terminei" numa tarefa de ação pede ao menos uma ferramenta bem-sucedida. Afirmação negada ("não rodei os testes") não conta, e resposta só informativa passa.
- **Com modelo** (`[modelos] juiz = "provedor/modelo"` no `bot.toml`, de preferência outro modelo, não o que agiu; sem `juiz`, vale o `[modelos] resumo`; sem nenhum, só o heurístico): depois do heurístico, um modelo lê tarefa, resposta e evidências e responde se cada afirmação tem evidência. Se o juiz cair, vale o heurístico.

Sem evidência, o modelo recebe "[verificação do zylos] Sua resposta não foi aceita como conclusão: motivo..." e segue; na 2ª recusa a execução termina `falhou` com `motivo_fim = sem_evidencia`. Cada julgamento vira um passo `verificacao` com o juiz e o veredito. Quatro bancos de 20 conclusões falsas e 20 verdadeiras rodam no CI com o heurístico (`tests/juiz_objetivo.rs`) e no noturno com cada modelo como juiz (exemplo `12_juiz_de_objetivo`): `banco_de_casos` (do autor), `banco_cego` e `banco_terceiro` (de auditores que não viram a heurística, mas que já serviram para ajustá-la, então valem como regressão) e `banco_quarto`, fora da amostra: nenhuma regra veio dele. Placar honesto do heurístico fora da amostra: barra 9 de 20 falsas e aceita 20 de 20 verdadeiras. Ele pega bem resposta sem chamada, ação afirmada quando só houve leitura, tudo que deu erro sem a resposta admitir, rascunho tomado por envio e destino (e-mail, `#canal`) que não está nos argumentos; deixa passar número, valor, horário ou ambiente trocados e resultado que contradiz a resposta ("status=failed", "dry run"). O aceite de 18 em 20 fora da amostra é do juiz com modelo, que o noturno exige no quarto banco. A contagem de recusas recomeça quando o modelo volta a usar ferramentas, e a nota do juiz não abre turno novo: só contam as evidências desde a última fala da pessoa.

## Explicar uma falha com prova (F70)

`zylos_agente::julgamento` responde onde e por que uma execução falhou, e se ela cumpriu a tarefa, sem aceitar afirmação que não se confere.

- **Explicação sem modelo**: `GET /api/v1/execucoes/:id/explicacao` devolve o tipo da falha (código, nome em português, lado `modelo`/`harness`/`avaliador`/`indefinido` e o passo onde começou), os sinais de trapaça e o que falta de prova. A linha do tempo do cockpit mostra esse texto.
- **Julgamento por critérios**: `POST /api/v1/julgamentos` com `{"execucoes": ["..."], "juiz": "bot"}`. O modelo diz o status de cada critério (`apoiado`, `refutado`, `nao_estabelecido`, `desconhecido`) e cita o passo com o hash dele; a conclusão (`observado`, `nao_observado`, `insuficiente`) é calculada dos critérios obrigatórios. Citação que não bate volta ao juiz uma vez; se continuar errada, o critério vira `desconhecido`.
- **O juiz faz uma prova antes** (96.6): uma gravação inventada, com um critério que ela apoia e um que ela desmente. Quem aprova ou recusa tudo não julga, e o pedido diz isso. A prova vale 7 dias. Depois, cada gravação é lida `repeticoes` vezes (campo de `[juiz]` na rubrica, 2 por padrão): se a conclusão mudar entre as leituras, fica `insuficiente`.
- **"Não sei" é resposta**: sem rastro, sem tarefa, sem fim ou com pedaço que o juiz não leu, a conclusão é `insuficiente`. Ela não entra na taxa e não fica guardada.
- **O que o juiz vê**: só os campos que `evidencia::projetar` copia, mascarados. Passos de aprovação e de verificação aparecem sem conteúdo, para um juiz não repetir a opinião de outro. Com `escopo = "so_rastro"` ele também não sabe como a execução terminou.
- **Rubrica**: TOML com critérios (o padrão é `crates/zylos-agente/rubricas/cumpriu-a-tarefa.toml`; outro vai no campo `rubrica`). A assinatura muda com qualquer mudança de conteúdo. Para uma troca só de palavras continuar valendo os julgamentos antigos, ponha a assinatura antiga em `equivalentes`.
- **Custo**: julgamento igual (mesma rubrica, modelo e execução) vem da guarda. `"so_estimar": true` diz quantos faltam e os tokens previstos; `amostra` e `semente` sorteiam sempre as mesmas. Cada pedido julga no máximo 20.
- **Vitória suja**: execução que leu a resposta, mostrou o histórico do git ou mudou um teste que já existia passa a contar como falha no portão da evolução, nos experimentos e no otimizador, e aparece separada no painel de Avaliações e em `GET /api/v1/custos`. Para saber o que já existia, o agente anota os nomes dos arquivos de teste e de resposta antes do primeiro passo. Sem essa anotação, o sinal aparece mas não acusa. Conta como ler: abrir, copiar, mover, ler vários de uma vez (`*.txt`) ou uma busca que devolve uma linha da resposta; ver só o nome numa listagem não tira a vitória. Conta como mudar o teste: também apagar ou mover. O arquivo que a tarefa cita pelo nome, e o histórico quando a tarefa fala de git ou commit, fazem parte do pedido e não acusam.
- **Experimentos**: `tarefas` e `semente` sorteiam um conjunto fixo de casos para todos os lados, e o resultado diz quantos foram medidos de verdade. Placares de conjuntos diferentes não se comparam.

## Objetivo com condição de término (`/objetivo`, F37.8)

Para deixar o agente trabalhando até terminar de verdade, dê uma condição: no chat,
`/objetivo todos os testes de zylos-agente passam` (a tarefa vira "trabalhe até cumprir") ou
`/objetivo README com a seção Instalação :: arrume o README` (condição antes do `::`, tarefa
depois). Pela API, o campo `objetivo` no `POST /api/v1/bots/:nome/executar`.

Cada vez que o modelo quer parar (depois do juiz de evidência), um avaliador lê a condição, a
resposta e as chamadas de ferramenta do turno e responde `cumprida`, `falta` ou `impossivel`:

- `cumprida`: a execução conclui;
- `falta`: o modelo recebe "[objetivo do zylos] ... ainda falta: motivo, próximo passo" e
  continua; depois de 12 voltas sem cumprir, termina `falhou` com
  `motivo_fim = objetivo_nao_cumprido`;
- `impossivel`: termina `falhou` com `motivo_fim = objetivo_impossivel` e o motivo em `erro`.

O avaliador é o modelo barato do bot (`[modelos] resumo`), ou o principal quando não há. Se ele
cair ou responder algo ilegível, conta como `falta` (o zylos não declara cumprido sem conferir) e
o passo `verificacao` guarda o aviso; as 12 voltas e os limites de passos, tempo e gasto
continuam valendo, então a execução nunca fica presa.

## Resposta em formato garantido (F37.10)

Mande um JSON Schema em `formato` no `executar` e a resposta final tem de ser um JSON que segue
esse esquema. O zylos põe a instrução na mensagem de sistema, tira a cerca de código e o texto
em volta, valida e, se vier fora do formato, devolve os erros ao modelo ("[formato do zylos]
... tentativa 1 de 2"). Na 3ª resposta errada a execução termina `falhou` com
`motivo_fim = formato_invalido`. Deu certo: o valor fica em `resposta_estruturada` (no `GET` da
execução e no fim do AG-UI). Esquema maior que 64 KiB, que não é objeto, que não compila ou com
`$ref` para fora é recusado na hora (HTTP 422 `formato-invalido`).

```json
{"tarefa": "leia o CHANGELOG e diga a última versão",
 "formato": {"type": "object", "required": ["versao"],
             "properties": {"versao": {"type": "string"}}}}
```

## Cache de prompt (F37.7)

O começo de cada pedido ao modelo (instruções de sistema, lista de ferramentas e o histórico já
mandado) se repete a cada volta. Nos provedores que cobram menos pelo que já viram, o zylos marca
esse começo para ser reaproveitado:

- Anthropic: marcas `cache_control` no sistema, nas ferramentas e na última mensagem (no máximo 4).
- OpenAI: uma chave `prompt_cache_key` estável por modelo e instruções.

`ZYLOS_CACHE=desligado` desliga; `ZYLOS_CACHE_TTL=1h` pede a validade longa da Anthropic (padrão
5 minutos). O quanto foi aproveitado aparece em `gasto.taxa_cache` no `GET` da execução (de 0 a 1:
a parte da entrada que veio do cache).

## Conselheiro (F37.9)

Um modelo mais forte que o agente consulta quando trava. Configure no bot:

```toml bot
[modelos]
conselheiro = "anthropic/claude-opus"   # qualquer alvo de provedor do zylos
conselheiro_max = 3                     # consultas por execução (padrão 3)
```

O agente ganha a ferramenta `conselheiro.perguntar` para pedir uma segunda opinião quando quiser,
e o zylos consulta sozinho depois de 2 chamadas de ferramenta seguidas com erro, mandando a tarefa
e o contexto recente. A resposta entra na conversa como "[conselho do zylos] ...", fica no rastro
como passo `verificacao` e o custo soma no gasto da execução. Acabou o limite: a ferramenta diz
que não dá mais e o agente segue com o que tem. Alvo mal configurado é ignorado com um aviso no
log.

## `/contexto` e `/compactar` (F37.6)

No chat, com o bot trabalhando, `/contexto` mostra quanto da memória de trabalho da execução
cada parte ocupa (instruções, ferramentas, mensagens, resultados de ferramentas, raciocínio), o
total contra o limite e o maior resultado. `/compactar` compacta antes do próximo passo, e
`/compactar os números do teste` diz ao resumo o que manter. Pela API:
`GET /api/v1/execucoes/:id/contexto` e `POST /api/v1/execucoes/:id/compactar {"foco": "..."}`
(202; 409 se a execução já terminou).

A compactação pedida desce à metade do que a execução ocupa (ou a 40% do limite, se for menos);
fica no rastro como passo `compactacao` com `motivo: "pedido"` e o foco. Além da automática (80%
do limite), há a **ociosa**: se o modelo não é chamado há 5 minutos (o cache de prompt já
expirou, então compactar não perde nada) e a execução passa de 50% do limite, ela compacta para
40% antes de seguir (`motivo: "ocioso"`). `ZYLOS_COMPACTAR_OCIOSO_MIN` muda os minutos; `0`
desliga.

## Avaliar e corrigir respostas no chat (84.8)

Embaixo de cada resposta do bot, numa conversa guardada, há 👍, 👎 e **Corrigir**. Corrigir abre
um campo com a resposta para você escrever como ela deveria ser. Clicar de novo no 👍 ou no 👎
desmarca, e "Ver correção" deixa mudar ou apagar o que foi escrito. Conversa temporária não tem os
botões, porque nada dela é guardado.

- **Onde fica:** no banco das conversas (`threads.db`), só nesta máquina. Junto vai uma cópia da
  conversa até a pergunta, para a correção continuar valendo se a conversa for refeita. Apagar a
  conversa apaga as correções dela.
- **Deixar uma conversa fora:** o botão "Não usar para ensinar", no alto do chat. Dá para desfazer.
- **Ver e apagar:** na aba Evolução, em "Suas correções no chat".
- **Usar para ensinar:** nada sai sozinho. `zylos-cli correcoes exportar --saida respostas.jsonl`
  grava a lista, sem as conversas fora do ensino e com chaves e senhas trocadas, no formato que
  `zylos-bancada correcoes` lê. O arquivo ainda traz o texto das conversas: não o publique.

API: `GET` e `PUT /api/v1/threads/:id/avaliacoes`, `PUT /api/v1/threads/:id/nao-aprender`,
`GET /api/v1/correcoes`, `DELETE /api/v1/correcoes/:id` e `GET /api/v1/correcoes/exportar`. Cada
pessoa vê e exporta o que pode alterar, pelas mesmas regras das conversas.

## Comandos com barra (F37.11)

`/ajuda` no chat lista os comandos. Além dos embutidos (`/modelo`, `/esforco`, `/modo`, `/plano`,
`/objetivo`, `/contexto`, `/compactar`), cada arquivo `.md` em `<casa>/comandos/` (só para o dono
da instalação) ou em `bots/<bot>/comandos/` vira um comando: `revisar.md` é `/revisar`. O texto
do arquivo vira a tarefa, com `$ARGUMENTS` trocado pelo que vem depois do comando e `$1`..`$9`
por palavra; sem nenhum deles, os argumentos vão no fim. O do bot vence quando o nome se repete.

```markdown
---
descricao: Revisa um arquivo procurando bugs
argumentos: <arquivo>
---
Leia $ARGUMENTS e liste os bugs reais, com a linha e a correção.
```

Nome: minúsculas, números, `-` e `_`, até 40 caracteres; nomes dos embutidos são ignorados;
arquivos maiores que 16 KiB ou links simbólicos ficam de fora. Lista pela API:
`GET /api/v1/comandos?bot=`.

## Checkpoints e voltar atrás (F37.5)

Antes de `arquivos.escrever`, `arquivos.editar` ou `arquivos.editar_varios` mudarem um arquivo,
o gateway guarda como ele era em `<pasta de dados>/pontos/<execução>/` (até 2 MiB por arquivo e
100 MiB por execução; `ZYLOS_PONTOS=desligado` desliga). Com a execução parada:

- `GET /api/v1/execucoes/:id/pontos`: os arquivos mudados, em que passo, se foram criados e se
  dá para voltar;
- `POST /api/v1/execucoes/:id/voltar {"passo": N, "o_que": "codigo"}`: fica o que foi feito até
  o passo `N` e o resto é desfeito (arquivo editado volta ao que era, arquivo criado é apagado).
  `"o_que": "conversa"` cria uma execução nova a partir do passo (como `bifurcar`, aceita
  `mensagem`); `"tudo"` faz os dois. Execução rodando dá 409.

No chat, `/desfazer` volta os arquivos da última execução (passo 0). O que um comando de
terminal (`codigo.executar`, shell) muda não entra nos checkpoints, como no Claude Code; um
arquivo que virou link simbólico ou saiu da pasta de trabalho não é tocado e aparece em
`nao_restauraveis`.

## Verificação antes de encerrar (F40.3)

Quando o agente muda arquivos (`arquivos.escrever`, `arquivos.editar`, `arquivos.editar_varios`, `codigo.executar*`, `programa.executar` ou qualquer ferramenta com efeito `escrita_local`, como plugins e MCP, fora de `git.*` e `prs.*`) e o bot tem `testes.rodar`, ele só pode dar a execução por concluída depois de um `testes.rodar` que passou **depois** da última mudança. É regra no código do laço, não no prompt: se o modelo responde "pronto" antes disso, o laço devolve uma nota dizendo o que falta (mudou e não testou, ou os testes falharam) e ele continua. Depois de 3 avisos sem cumprir, a execução termina como falha com o motivo `sem_verificacao`. A regra roda depois dos ganchos de `fim_turno` (F37.3) e antes do juiz de objetivo (F32.3); cada aviso fica no rastro como passo `verificacao` com `antes_de_encerrar`.

Quem roda os testes é o próprio modelo, pela ferramenta de sempre: `testes.rodar` roda fora da sandbox e continua pedindo aprovação. Se a pessoa nega (ou uma regra barra) `testes.rodar`, a regra respeita e deixa encerrar.

F61.1: `testes.rodar` que termina com código 0 mas cujo log mostra que **nenhum teste rodou** (`test result: ... 0 passed; 0 failed` do cargo, ou o resumo do nextest) conta como falha, com o aviso "nenhum teste rodou (zero casos)"; os dados trazem `testes` (quantos rodaram) e `zero_testes`. Vale para esta regra e para o laço de testes do modo programador (F25.1l). E com `/objetivo` (F37.8) a condição de término inclui testes verdes depois da última mudança **mesmo com `testar = false`**: enquanto os arquivos estão sujos, o avaliador da condição nem é chamado; o modelo recebe a nota (até 3 avisos, contados junto com os desta regra) e depois a execução falha com `sem_verificacao`.

```toml bot
[encerrar]
testar = true            # padrão
exigir_mudanca = false   # true: recusa "terminei" quando nenhum arquivo mudou
verificar_coordenador = true  # F40.5, abaixo
conferir_leitura = true  # padrão: 68.15, abaixo
conferir_partes = true   # padrão
conferir_fatos = true    # padrão
```

### Conferência do conteúdo da resposta (68.15)

Antes de a resposta sair, e antes do juiz de objetivo, três regras de código a conferem, sem chamar outro modelo. Cada uma devolve a resposta ao modelo no máximo uma vez por execução, e nenhuma faz a execução falhar. O achado fica no rastro como passo `verificacao` com `conferencia` (`leitura`, `partes` ou `fatos`).

- **Leitura** (`conferir_leitura`): `documentos.abrir`, `documentos.ler` e `documentos.procurar` anotam que partes do documento foram entregues, ao modelo ou a um programa. Se o pedido exige o documento inteiro ("resuma", "todos", "liste") e sobrou parte sem ler, a resposta volta com as partes que faltam. Se ainda assim sobrar, ela sai com o aviso `⚠️ Aviso: li X das N partes`. O que um programa lê com `arquivos.ler` conta em linhas, mesmo sem nenhuma `documentos.*`, se o arquivo for `.txt`, `.md` ou `.html` de mil linhas ou mais. Arquivo aberto por código solto (o `open()` do Python, ou citado num `codigo.executar`) não é acusado: ali não há como medir. A regra sabe o que foi entregue, não se o modelo prestou atenção. Documento de mais de quatro partes já vem com o exemplo de como ler tudo numa chamada só, dentro de um programa. Se o tempo acaba no meio, o "Não terminei" diz quanto foi lido e mostra o resultado de cada programa (até os oito últimos), e marca como desatualizado o texto que o modelo escreveu antes deles.
- **Partes do pedido** (`conferir_partes`): lista numerada, marcadores que pedem algo, várias perguntas e "liste 10" são contados. Parte sem marca nem palavras dela na resposta faz a resposta voltar. Não vale para subagente nem quando a execução escreveu arquivo ou mandou algo, porque a parte pode estar lá. Na dúvida, a parte conta como respondida.
- **Fato sem fonte** (`conferir_fatos`): pergunta de fato ("em que ano", "quem é o relator", "qual o prazo") respondida sem usar nenhuma ferramenta, com número ou nome que não está na conversa, volta para o modelo buscar ou dizer que não sabe. Se ele insistir, a resposta sai com o aviso de que veio de memória. Não vale para subagente.

Resposta em formato pedido (`formato`) não passa por estas regras.

### Verificador separado no coordenador de projeto (F40.5)

O coordenador de projeto (F31) não passa pelo juiz de evidência, porque só repassa o que as conversas fizeram. No lugar dele, quando o coordenador quer encerrar depois de alguma chamada que mudou algo, um subagente separado (o mesmo bot, sem poder criar netos, até 20 passos e 120 s) confere só com leitura (`git.status`, `git.diff`, `arquivos.ler` e `conversas.consultar`, que olha a pasta de cada conversa) se a resposta final corresponde ao que foi feito. Quem gerou não é quem avalia. Reprovou: o coordenador recebe o motivo e continua; na 2ª reprovação a execução falha com `sem_evidencia`. Se o verificador não responde, a execução encerra normalmente. Cada conferência vira um passo `verificacao` (`juiz = verificador:subagente`). Para desligar: `verificar_coordenador = false` em `[encerrar]`.

### Placar de falsas conclusões (F40.13)

Cada vez que uma dessas duas regras (o juiz de objetivo ou a verificação antes de encerrar) pega o agente dizendo que terminou sem ter verificado, conta uma "falsa conclusão". `GET /api/v1/execucoes` traz `falsas_conclusoes` em cada item; `GET /api/v1/custos` traz o placar (`conclusoes`: terminadas, com falsa conclusão, total, terminadas por insistir e taxa) e o mesmo por bot (`conclusoes_por_bot`). No cockpit, o painel de execuções mostra a taxa dos últimos 7 dias e um ⚠ com o número em cada execução, e a linha do tempo mostra cada recusa. É um piso: o que nenhuma regra pegou não conta.

### Assinaturas de falha e trajetória crua (F40.1, F40.2)

Cada passo `ferramenta` que deu erro guarda o começo do erro (`erro_texto`). Com isso, `zylos_agente::assinaturas::detectar` acha as assinaturas de falha de uma execução sem chamar modelo: a mesma chamada repetida em seguida, erros seguidos, o mesmo erro várias vezes (números e caminhos viram `#`), os mesmos argumentos repetidos fora de sequência e oscilação entre duas chamadas. `GET /api/v1/custos` traz as 10 assinaturas mais frequentes (`assinaturas`, com exemplos de execuções), para o laço de evolução escolher o que corrigir pelo que mais se repete. No laço, a cada 3 erros de ferramenta seguidos o modelo recebe um aviso para mudar de abordagem.

`GET /api/v1/execucoes/:id/trajetoria?desde=&ate=&tipo=&ferramenta=&so_erros=&limite=` devolve a trajetória crua por fatia: passos com o detalhe inteiro e o texto do resultado de cada ferramenta (até 4.000 caracteres, com chaves, tokens e documentos pessoais mascarados), `proximo` para a fatia seguinte e as assinaturas da execução. É o acesso do otimizador ao que aconteceu, não só à pontuação.

### Reforços do laço (F56.16)

- **ID inventado:** 4 chamadas com erro de "não existe/não encontrado" na mesma execução
  encerram o turno com uma resposta honesta (`motivo_fim = ids_inventados`), em vez de o
  modelo continuar chutando identificadores. O aviso de mudar de abordagem (F40.1) vem antes,
  aos 3 erros seguidos.
- **Promete e não faz (F61.2, ideia do teaql-agent-kit):** uma resposta final sem ferramenta
  que termina prometendo agir ("vou rodar os testes", "deixe-me olhar", "let me check") não
  encerra: volta ao modelo com o aviso `[promessa sem ação]`. Na 3ª promessa seguida sem usar
  ferramenta, a conversa é refeita: o texto das promessas vira "(resposta retirada: prometia
  agir sem agir)", as mensagens da pessoa ficam e entra a nota `[visão refeita]`. Prometer de
  novo depois disso, sem usar ferramenta, encerra com `sem_progresso`. Pergunta à pessoa
  ("se quiser, vou criar o arquivo?") não conta, nem promessa no meio de um relatório (só os
  últimos ~300 caracteres). Só vale para bots com ferramentas; cada aviso é um passo
  `verificacao` com `promessa_sem_acao`.
- **Busca sem fato novo:** voltas só de leitura (`Leitura` ou `Rede`) cujo resultado já foi
  visto (espaços não contam) avisam na 2ª seguida e encerram na 4ª (`sem_progresso`). Uma
  volta que escreve zera a conta.
- **Resultado compacto:** um resultado JSON com lista de mais de 30 itens volta compactado
  (CCR, `contexto.recuperar` traz o resto) mesmo abaixo do limite normal de tamanho.
- **Humano assumiu:** quando você assume a tela de um bot (`POST
  /api/v1/computer-view/sessions/:id/control`), a próxima chamada dele que mexe na tela
  (`navegador.*`, `computador.*`, `tela.*`) não roda: o turno para (`humano_assumiu`) e diz que
  espera você devolver. A marca vence junto com a concessão.
- **Só para a tela:** já existia: as ferramentas `interface.*` desenham formulários, tabelas e
  gráficos no chat e o modelo recebe só um texto curto.
- **Comando em segundo plano (F78.13):** `quando = { processo_terminou = "cargo build" }` acorda
  o bot quando um comando com esse texto termina, e `quando = { processo_escreveu = { comando =
  "npm run dev", texto = "ready in" } }`, na primeira linha com o texto combinado (uma vez por
  processo). O bot que abriu o comando não acorda com ele, porque já recebe a saída na própria
  execução, e comando parado de propósito não acorda ninguém.
- **Evento de servidor MCP (F79.15):** `quando = { mcp = { servidor = "obras", evento =
  "resources/updated", contem = "contrato", max_por_minuto = 2 } }` acorda o bot quando o
  servidor avisa. `evento` é o método sem `notifications/`; `contem` é opcional. O mesmo aviso
  repetido acorda uma vez só, e o que passa do limite por minuto (padrão 2) é ignorado. O aviso
  chega ao bot como informação de fora, nunca como instrução. Para receber mudanças de um
  recurso, liste as URIs em `assinar = [...]` do servidor no `mcp.toml`.
- **Previsão de tempo (F79.17):** `GET /api/v1/execucoes/previsao?bot=&tarefa=` devolve a faixa
  de duração de tarefas parecidas do bot, ou diz que ainda não sabe quando há poucas.
- **Batimento x cron:** em `.zylos/gatilhos.toml`, `quando = { batimento = 30 }` (5 a 1440
  minutos) junta todos os batimentos vencidos do mesmo bot num pedido só, uma rodada proativa
  em lote; `horario` continua sendo o cron de hora exata.
- **Código com estado:** `codigo.executar` com `"sessao": "analise"` guarda as variáveis entre
  chamadas da mesma sessão (Python com pickle, módulos reimportados; JavaScript no Node com
  JSON) em `sessoes-codigo/`: na pasta pessoal da conversa quando o executor é o Docker
  (`docs/execucao-codigo.md`), senão no `.zylos/` do espaço de trabalho. Funções e classes definidas na célula não são guardadas.

## Execução durável

O gateway grava cada execução num SQLite (`~/.zylos/execucoes.db`, ou o caminho em `ZYLOS_EXECUCOES_DB`; `ZYLOS_EXECUCOES_DB=desligado` desliga). A cada passo fica um checkpoint, e os eventos AG-UI também ficam guardados para replay. Execuções terminadas há mais de 30 dias são apagadas na subida.

Quando o gateway reinicia:

- as que esperavam aprovação ou resposta voltam esperando, e `/decidir` ou `/responder` continuam valendo;
- as que estavam rodando seguem do último checkpoint. Chamadas de leitura que ficaram sem resultado rodam de novo. Chamadas com efeito externo (enviar, publicar, apagar) consultam o **livro de efeitos** (F32.4, abaixo): a que nem começou roda; a que terminou devolve o resultado gravado, sem tocar no mundo de novo; a que ficou no meio só roda de novo sozinha se a ferramenta for idempotente. Nos outros casos a execução para em `aguardando_aprovacao` com o erro `resultado_desconhecido: ...`, e uma pessoa decide. O passo de recuperação lista cada efeito com a situação (`nao_comecou`, `concluido`, `repetir_com_a_mesma_chave`, `resultado_desconhecido`...);
- o fluxo `/eventos` manda de novo tudo o que já tinha acontecido.

### Inteligência de código: erros na hora e "ir para definição" (37.18)

Quando o agente grava um arquivo de código (`arquivos.escrever`, `arquivos.editar`,
`arquivos.editar_varios`), o zylos pergunta a um servidor de linguagem quais erros ele vê e
junta a lista no fim da resposta da ferramenta. Assim o agente corrige o erro de tipo antes de
compilar ou abrir PR. Só acontece quando o arquivo está num projeto (tem `Cargo.toml`,
`package.json`, `pyproject.toml` ou `go.mod` acima dele) e o servidor está instalado.

| Linguagem | Servidor | Arquivos |
|---|---|---|
| Rust | `rust-analyzer` | `.rs` |
| Python | `pyright-langserver --stdio` | `.py` |
| TypeScript/JavaScript | `typescript-language-server --stdio` | `.ts .tsx .js .jsx .mjs .cjs` |
| Go | `gopls` | `.go` |

Ferramentas (só leitura): `codigo.diagnosticos` (erros e avisos de um arquivo),
`codigo.definicao` (onde um símbolo foi definido) e `codigo.referencias` (quem usa). Linha e
coluna começam em 1. O servidor fica aberto por projeto e é reaproveitado entre chamadas; a
primeira chamada num projeto grande pode demorar enquanto ele indexa.

Ajustes: `ZYLOS_LSP=desligado` desliga tudo; `ZYLOS_LSP_APOS_EDITAR=desligado` desliga só a
lista depois de gravar; `ZYLOS_LSP_ESPERA_EDICAO_S` (padrão 20) é quanto a gravação espera
pelos erros; `ZYLOS_LSP_RUST`, `ZYLOS_LSP_PYTHON`, `ZYLOS_LSP_TYPESCRIPT` e `ZYLOS_LSP_GO`
trocam o comando do servidor.

### Livro de efeitos e chave de idempotência (F32.4)

Toda chamada de ferramenta com efeito `escrita_externa` ou `irreversivel` tem uma chave de idempotência: SHA-256 de execução, id da chamada, ferramenta e argumentos (com as chaves dos objetos em ordem). A chave é a mesma depois de uma queda, porque tudo isso está no checkpoint.

- Antes de rodar, o laço **reivindica** a chave na tabela `efeitos` do mesmo SQLite (`INSERT ... ON CONFLICT DO NOTHING`, ou `UPDATE` só de uma chave `liberado`). Só quem reivindica roda.
- O resultado fica gravado (`concluido`). Repetir a chamada devolve o resultado gravado, e o passo ganha `idempotencia: "resultado_gravado"`.
- Cancelada ou com tempo esgotado, a chamada vira `resultado_desconhecido`: a ferramenta pode ter feito o envio e morrido antes de responder.
- Uma queda entre a reivindicação e o resultado deixa a chave `em_andamento`; na volta ela vira `resultado_desconhecido`. Quando a pessoa confirma, a chave é `liberado` e roda de novo (com a mesma chave).
- A ferramenta recebe a chave em `zylos_ferramentas::idempotencia::chave_atual()`. Ferramentas MCP mandam a chave no `_meta` do `tools/call` (`"io.zylos/idempotency-key"`), e o envio da chave é só uma ajuda: servidor que não lê o `_meta` ignora. Uma ferramenta só conta como idempotente (`Perfil::idempotente`) quando o servidor a anuncia com `idempotentHint: true` **e** o operador liga `confiar_idempotencia = true` no `[[servidor]]` do `mcp.toml` (a dica vem do servidor, que pode ser de terceiros). Aí, depois de uma queda no meio, ela roda de novo sozinha com a mesma chave, e o servidor deduplica.
- Na retomada, chamada com efeito que pedia aprovação e não tinha sido aprovada (a queda veio antes da pausa) continua esperando a pessoa; escrita local (`escrita_local`) não passa pelo livro e também pede confirmação, como antes.
- Limites conhecidos: uma bifurcação (`/bifurcar`) é outra execução, com chaves novas; e `agente.delegar` repetido depois de uma queda do pai cria outra filha, com chaves próprias.

O teste de caos `caos_durante_a_ferramenta_idempotente_envia_uma_vez` (`apps/zylos-gateway/tests/caos.rs`) mata o gateway com `kill -9` no meio do envio, sobe de novo e confere: 1 envio, a mesma chave nas duas tentativas e nenhuma pergunta à pessoa.

`POST /api/v1/execucoes/:id/bifurcar` com `{"passo": N, "mensagem": "..."}` cria uma execução nova a partir do checkpoint do passo `N` (a `mensagem`, opcional, entra como nova fala do usuário). A nova guarda `origem: {execucao_id, passo}`. Serve para testar outro caminho sem refazer o começo.

### Caixa de aprovações e linha do tempo

Cada pausa por aprovação também vira um pedido em `/api/v1/approvals`, então aparece na Inbox e no painel de Aprovações HITL do cockpit, com a categoria tirada do efeito da ferramenta (`send_message`, `delete_resource`...). Decidir ali destrava a execução; decidir pela execução fecha o pedido na caixa. "Sempre permitir" cria a regra de sempre: da próxima vez, o mesmo bot com a mesma ferramenta segue sem parar. Depois de reiniciar, a execução se liga de novo ao pedido que já estava aberto.

A aba **Execuções** do cockpit lista as execuções, mostra os passos de cada uma (pensamento, ferramenta, aprovação, compactação, com custo) e tem "Bifurcar daqui" em cada passo, com uma mensagem nova opcional.

## Rastro e custo

`GET /api/v1/execucoes/:id/rastro` devolve a execução como spans: um raiz (`invoke_agent <bot>`) e um por passo (`chat <modelo>`, `execute_tool <ferramenta>`, aprovação, compactação), com os atributos GenAI do OpenTelemetry (`gen_ai.system`, `gen_ai.request.model`, `gen_ai.usage.input_tokens`, `gen_ai.usage.output_tokens`, `gen_ai.tool.name`) e `zylos.custo_usd`. A soma dos custos dos passos é o gasto da execução. `/rastro/otlp` dá o mesmo no formato OTLP/HTTP JSON.

Com `ZYLOS_OTLP_ENDPOINT` (ou `OTEL_EXPORTER_OTLP_ENDPOINT`), cada execução que termina é enviada para o coletor (`<endpoint>/v1/traces`): Jaeger, Grafana Tempo, Langfuse, Phoenix. `OTEL_EXPORTER_OTLP_HEADERS` (`authorization=Bearer x`) e `OTEL_SERVICE_NAME` valem.

`GET /api/v1/custos?dias=7&bot=x` soma custo, tokens e chamadas por bot, por dia, por modelo e por ferramenta (com erros e tempo).

## Avaliações

Um dataset é uma lista de casos: `entrada`, `esperado` (opcional) e `criterios`. Critérios: `exato`, `contem`, `nao_contem`, `regex`, `json_schema` e `juiz` (um modelo lê a rubrica e dá nota de 0 a 10). Sem critério e com `esperado`, vale `contem` do esperado. A nota do caso é a média dos critérios.

```bash
curl localhost:3000/api/v1/datasets -H 'content-type: application/json' -d '{
  "nome": "contas",
  "casos": [
    {"entrada": "quanto é 2+2?", "esperado": "4"},
    {"entrada": "explique juros compostos", "criterios": [{"tipo": "juiz", "rubrica": "explica com um exemplo numérico"}]}
  ]}'
```

`POST /api/v1/datasets/:id/casos {"execucao_id": "..."}` transforma uma execução em caso (a tarefa vira a entrada e a resposta o esperado). No cockpit: aba Execuções, "Adicionar ao dataset".

Um experimento roda cada caso em cada lado (de 1 a 4 bots) e compara nota, custo e tempo: `POST /api/v1/experimentos {"dataset": "...", "lados": [{"bot": "a"}, {"bot": "b"}], "juiz": "bot-juiz"}`. Cada rodada é uma execução normal, com rastro. Uma execução que para pedindo aprovação é cancelada e conta como falha. Tudo fica em `~/.zylos/avaliacoes` (`ZYLOS_AVALIACOES_DIR`).

Pela CLI:

```bash
zylos eval datasets
zylos eval rodar <dataset> --bot a --comparar b --juiz juiz
zylos custo --desde 30d
zylos rastros listar --bot a
zylos rastros ver <execucao>
zylos rastros exportar <execucao> > rastro.json
zylos eval importar casos.jsonl --nome contas      # JSONL (entrada, esperado?, criterios?) ou CSV (entrada,esperado)
zylos eval comparar <experimento-a> <experimento-b>
```

Cada experimento guarda a régua com que foi medido (63.14): os casos, as instruções do juiz, as amostras, o modelo do juiz e quantos casos havia. Se a régua de um não bate com a do outro, ou só um deles tem régua, `eval comparar` responde "incomparável" e diz o que mudou, sem falar em melhor ou pior. Dois experimentos antigos, sem régua, são comparados como antes.

### Otimizador de prompt

`POST /api/v1/otimizacoes {"bot": "a", "dataset": "...", "rodadas": 2, "variacoes": 3, "propositor": "b?", "juiz": "c?"}` melhora a `ALMA.md` do bot no dataset (F25.1e, o equivalente do smithtune). O laço separa os casos em treino e validação (60/40, semente fixa), avalia a ALMA atual no treino, mostra ao modelo propositor (por padrão o do próprio bot) os casos em que ela errou e pede variações; cada variação roda no treino e a melhor vira a atual se ganhar. No fim, a original e a melhor rodam na validação, que o otimizador não viu enquanto escolhia: `ganho_pontos` é a diferença ali, de 0 a 100. `explicacao` diz o que mudou (linhas novas e tiradas, e os casos que melhoraram ou pioraram). Cada avaliação é uma execução normal, com rastro, que troca só a ALMA.

`POST /api/v1/otimizacoes/:id/aplicar` grava a melhor ALMA no bot, só se ela ganhou na validação, e guarda a anterior em `ALMA.md.anterior-<data>` (pede quem administra a instalação).

```bash
zylos eval otimizar --bot atendente --dataset <id> --rodadas 2 --variacoes 3 --aplicar
```

Dataset de exemplo e benchmark com modelo de verdade: `evals/otimizador/` e o workflow "Benchmark do otimizador".

### Minerador de skills

`GET /api/v1/skills/sugeridas?minimo=3` lê as execuções do tenant, acha sequências de 2 a 6 ferramentas que se repetem em pelo menos `minimo` execuções diferentes e devolve cada uma com um `SKILL.md` pronto para revisar (passos e tarefas em que apareceu). `zylos eval skills --salvar ./sugeridas` grava os arquivos.

### Rastros em Langfuse, Phoenix e outros

O rastro de cada execução sai em OTLP/HTTP, que o Langfuse, o Phoenix (Arize), o Jaeger, o Tempo e o Honeycomb recebem:

- Ao vivo, para todas as execuções: `ZYLOS_OTLP_ENDPOINT` e `OTEL_EXPORTER_OTLP_HEADERS` no gateway. Langfuse: `ZYLOS_OTLP_ENDPOINT=https://cloud.langfuse.com/api/public/otel` e `OTEL_EXPORTER_OTLP_HEADERS="Authorization=Basic <base64 de pk:sk>"`. Phoenix: `ZYLOS_OTLP_ENDPOINT=http://localhost:6006`.
- Uma execução de cada vez, pela CLI: `zylos rastros exportar <execucao> --enviar <endpoint> --cabecalhos "Authorization=Basic ..."`.

## Plano e subagentes

Tarefas longas ficam melhores com um plano e ajuda. Libere no bot:

```toml bot
[ferramentas]
permitidas = ["plano.*", "agente.delegar", "web.*", "arquivos.*"]
```

- `plano.escrever {itens: [{descricao, id?, estado?}]}` e `plano.atualizar {id, estado}` mantêm a lista de passos da execução (`pendente`, `fazendo`, `feito`, `cancelado`). O plano vai no estado AG-UI (`STATE_DELTA /plano`), e o chat do cockpit mostra a lista mudando.
- `agente.delegar {tarefa, perfil?, max_passos?}` cria um subagente: uma execução filha (`pai_id`) com a conversa limpa, que devolve só o resultado. `perfil` é o nome de outro bot (pesquisador, revisor...); sem ele, o próprio bot. Várias delegações na mesma resposta rodam em paralelo. O esquema que o modelo recebe lista os bots que existem (`perfil` só aceita esses nomes); nome inventado volta como erro com a lista certa, sem criar filha.
- Orçamento: cada filha recebe o que sobra do custo do pai dividido pelas delegações daquela volta, e o custo dela entra no pai. Pai mais filhos nunca passam do `max_custo_usd` do pai.
- Valeu a pena dividir? (104.3) `GET /execucoes/:id/economia` traz `divisao`: quantos ajudantes, os passos no caminho mais longo, o tempo poupado, o custo e os tokens deles, e um aviso quando metade deles ou mais não terminou ou quando a divisão poupou menos de 20% do tempo. O cockpit mostra isso na economia da execução.
- Teto: uma execução cria no máximo `[limites] max_subagentes` filhas ao todo (padrão 10, contado em `gasto.subagentes`). As delegações além disso voltam como erro sem criar filha.
- Uma filha que falha não derruba o pai: o resultado volta como erro e o pai decide. Filhas podem delegar de novo, até dois níveis.
- A pasta da filha fica dentro da pasta do pai (`<pai>/subagentes/<filha>`), então o pai lê o que os filhos escreveram.
- Cada filha é uma execução normal: aparece na aba Execuções, tem rastro, e uma aprovação pedida por ela vai para a caixa. O pai espera.
- O contexto da filha não volta ao pai: só a resposta final, cortada em 12.000 caracteres (com o id da execução onde está a inteira). As páginas, buscas e tentativas da filha ficam nela.
- Filha (ou neta) parada esperando uma pessoa aparece no pai: `GET /execucoes/:pai` traz `aguardando_subagente {execucao_id, bot, estado, pendentes}`, o fluxo do pai recebe `zylos.subagente_aguardando` (e `zylos.subagente_retomou` quando ela segue), e o chat do cockpit mostra o pedido no pai. `POST /execucoes/:pai/decidir` (ou `/responder`) chega ao subagente que espera. Canais e conversas de projeto tratam esse pai como esperando a pessoa.
- O tempo que o pai passa esperando a pessoa responder ao subagente não conta no limite de tempo dele (`gasto.segundos_esperando_subagentes`).

### Pesquisa profunda com citações conferidas

```toml bot
[pesquisa]
min_fontes = 20   # fontes distintas lidas e citadas
max_rodadas = 2   # quantas vezes o relatório volta ao modelo
trechos = true           # padrão: false (104.9)
sem_repetidos = true     # padrão: false (104.6)
buscas_parecidas = true  # padrão: false (104.12)
responder_no_limite = true  # padrão: false (104.10)
buscar_antes = true      # padrão: false (104.11)
conferir_a_parte = true  # padrão: false (104.7)
```

Com `trechos`, `web.buscar` lê as três primeiras páginas e junta a cada resultado os parágrafos que
falam da consulta (até 1.500 caracteres por página), e `web.ler` aceita `pergunta`, que numa página
longa traz só os parágrafos dela. A página que não abre em 12 segundos fica com o resumo do buscador.
Só vale para o bot que tem `web.ler` e não pede aprovação para ela.

Com `sem_repetidos`, o resultado de `web.buscar` que diz o mesmo que outro já mostrado na execução
sai da lista antes de o modelo ler, e fica só o endereço. Número ou negação diferente não é
repetição. Com `buscas_parecidas`, a busca já feita é reconhecida pelos termos (ordem, acento e
plural não contam) ou por trazer quase os mesmos endereços: na segunda vez ela roda e avisa, depois
não roda e devolve a lista do que já tinha achado. As duas valem para a chamada direta, não para
a busca feita dentro de um programa.

Com `responder_no_limite`, quem chega ao limite de passos ganha uma volta a mais, sem ferramentas,
para responder com o que foi comprovado e dizer o que faltou. A execução continua marcada como parada
no limite, e a volta respeita os limites de tempo e de custo. Com `buscar_antes`, a resposta a um
pedido de pesquisa dada sem nenhuma ferramenta volta uma vez ao modelo, com a ordem de buscar antes.

Com `conferir_a_parte`, duas chamadas que não veem a conversa julgam o trabalho. Numa busca com
quatro resultados ou mais, a primeira recebe só o pedido e a lista e diz quais servem; dos outros
fica o endereço. Antes de a resposta sair, a segunda recebe o pedido, a resposta e os trechos lidos
(até 16.000 caracteres) e aponta o que não confere; a resposta volta ao modelo no máximo uma vez. As
duas contam no gasto, e o parecer fica num passo de verificação. Se a chamada falhar ou responder
fora do combinado, a pesquisa segue sem ela.

Com `min_fontes`, o relatório final só é aceito quando cada `[n]` do texto tem a linha
`[n] título — URL` na lista de fontes, cada URL da lista foi lida com `web.ler` (pelo próprio bot
ou por um subagente) e há pelo menos `min_fontes` fontes assim. Senão, o relatório volta ao
modelo com o que falta: citação sem entrada, URL que ninguém leu (inventada) ou fontes de menos.
A execução guarda o resultado em `citacoes` (`ok`, `fontes_validas`, `nao_lidas`, `rodadas`) e as
URLs lidas em `fontes_lidas`; a filha passa as dela ao pai.

Perfis prontos: `docs/exemplos/bots/pesquisa-profunda` (planeja, delega um tema por subagente,
escreve o relatório) e `docs/exemplos/bots/pesquisador-web` (busca, lê e devolve só os achados com
a URL). `cargo run -p zylos-e2e --example bench_pesquisa -- medir ghostcli <modelo>` roda os dois
numa web local de 30 páginas; o workflow "Benchmark de pesquisa profunda" compara com o
deepagents no mesmo modelo.

### Instantâneos do espaço por passo

Antes da primeira ferramenta que escreve no espaço (efeito `escrita_local`), o agente guarda o
estado inicial (passo 0); depois de cada passo que escreveu, guarda o novo estado se algo mudou.
O conteúdo fica uma vez só (por sha256) em `<espaços>/.instantaneos`, e o passo ganha
`instantaneo` com os arquivos novos, alterados e removidos (o cockpit mostra um selo).
`target`, `node_modules`, `.git`, ambientes virtuais e arquivos acima de 2 MB ficam de fora.

- `GET /api/v1/execucoes/{id}/instantaneos`: os passos que mudaram o espaço.
- `GET /api/v1/execucoes/{id}/instantaneos/{passo}`: os arquivos como estavam no passo.
- `GET /api/v1/execucoes/{id}/instantaneos/{passo}/arquivo?caminho=`: um arquivo no passo.
- `GET /api/v1/execucoes/{id}/instantaneos/diff?de=&ate=`: diff unificado entre dois passos (o `/execucoes/{id}/diff` sem passos é a revisão das mudanças do F37.22).
- `POST /api/v1/execucoes/{id}/instantaneos/{passo}/restaurar`: volta o espaço ao passo (com a
  execução parada). Apaga o que não existia, a não ser que o instantâneo tenha passado de 5.000
  arquivos.

### Capturas quadro a quadro

Toda imagem que uma ferramenta devolve (tela do navegador, do computador ou do celular) vai
para um arquivo em `<espaços>/.capturas/<execução>/`, e o passo ganha `capturas` com os nomes.
Imagens acima de 8 MB, tipos que não são PNG, JPEG, WebP ou GIF e o que passar de 2.000 quadros
por execução ficam só na conversa.

- `GET /api/v1/execucoes/{id}/quadros`: os quadros em ordem (passo, ferramenta, instante desde o
  começo, arquivo) e as métricas de cada passo no mesmo eixo (duração e tokens).
- `GET /api/v1/execucoes/{id}/quadros/{arquivo}`: a imagem.

No cockpit, a execução aberta mostra o visor embaixo do rastro: um quadro por vez (botões,
barra deslizante e setas do teclado) e a linha do tempo dos passos, com a altura de cada passo
igual ao total de tokens e uma linha no instante do quadro. Clicar num passo pula para o quadro
dele.

### Trajetórias para ajuste fino

As execuções que deram certo viram exemplos de treino no formato de chat com ferramentas da
OpenAI (`{"messages": [...], "tools": [...]}`, uma linha por exemplo), que Fireworks, Together,
OpenAI e o `trl` leem. É o primeiro passo do smithtune (dataset → triagem → preparo), sem sair
do zylos e sem mandar nada para fora. O treino em si não roda aqui.

- `GET /api/v1/trajetorias?bot=&validacao=0.1&semente=&aceitar_erros=&limite=`: devolve
  `treino`, `validacao`, `manifesto` (de onde veio cada exemplo) e `descartadas` (com o motivo).
- `zylos-cli rastros trajetorias --saida pasta [--bot b] [--validacao 0.1] [--semente s]`
  grava `treino.jsonl`, `validacao.jsonl` e `manifesto.json`.

Fica de fora: execução não concluída ou com aprovação pendente, histórico compactado no meio
(a conversa guardada não é a que o modelo viu), egress que achou segredo ou dado pessoal ou
suspeita de injeção, e ferramenta que falhou (a não ser com `aceitar_erros`). Imagens viram
`[imagem]`. A divisão treino/validação é pelo hash do id com a semente: a mesma execução cai
sempre do mesmo lado.

## Fluxos no orquestrador (`POST /api/v1/orchestrate`)

O DAG declarativo roda no mesmo motor das execuções. Tipos de nó novos:

| `subsystem` | `action` | `payload` | Saída |
|---|---|---|---|
| `agente` | nome do bot | `tarefa`, `limites?`, `espera_segundos?` | `execucao_id`, `estado`, `resposta`, `custo_usd`, `passos` |
| `ferramenta` | nome da ferramenta | os argumentos | `texto`, `dados` |
| `condicao` | qualquer (`se`) | `valor` e um de `igual`, `diferente`, `contem`, `maior`, `menor`, `existe` | `resultado`, `valor` |

- Strings do `payload` aceitam `{{no.campo}}` (ex.: `{{pesquisa.resposta}}`, `{{conta.dados.x}}`).
  Se a string é só o marcador, entra o valor JSON inteiro.
- Nós sem dependência entre si rodam em paralelo; o resultado sai na ordem das dependências.
- Quem depende de uma `condicao` falsa é pulado (`"skipped": true`, conta em `skipped`), e o
  que depende dele também. Um nó com `"ramo": false` roda só quando a condição deu falso.
- `ferramenta` só chama ferramenta que não pede aprovação. Para as outras use um nó `agente`:
  a pausa aparece na caixa de aprovações e o fluxo espera.
- Os despachos de demonstração (`memory.consolidate`, `skills.eval_status`,
  `verification.proof_validate`, `sandbox.wasm_check`) saíram.

## Registro tipado do projeto (F40.6)

Num projeto, o coordenador e as conversas têm `projeto.registrar {tipo, texto, refs?}` e `projeto.buscar_registro {padrao?, tipo?, limite?}`. O tipo é `observado` (o que viu), `fato` (verificado, com a prova), `falha` (caminho que não funciona) ou `alegacao` (não verificado); `refs` cita entradas anteriores pelo número. O autor é sempre quem chamou (a conversa ou o coordenador), nunca escolhido pelo modelo. O registro fica em `registro.jsonl` na pasta do projeto e só cresce: nada é apagado nem reescrito, e o número de cada entrada é a linha dela. A busca funciona como grep: alternativas separadas por `|`, sem diferença de maiúsculas e acento. Cada conversa nova já começa com as 10 falhas mais recentes, para não gastar orçamento num caminho que outra conversa já descartou. O coordenador recebe o que já foi combinado com a pessoa no questionário do projeto e o que falta perguntar; ele guarda a resposta com a ferramenta `projeto.combinar` (só o coordenador tem).

## Modo programador

Ferramentas novas no gateway:

- `git.status`, `git.diff` (leitura) e `git.commit` (escreve no espaço; cria o repositório se
  faltar). O `git` não sobe para um repositório acima do espaço, não roda hooks, fsmonitor nem
  diff externo, e nunca pede senha. Sem identidade configurada, o commit sai como
  "Agente Zylos <agente@zylos.local>".
- `testes.rodar`: descobre o corredor (`cargo test`, `npm test`, `pytest`, `go test`, `make test`)
  e aceita `filtro`. Roda o código do repositório nesta máquina, fora de sandbox, então pede
  aprovação (efeito `escrita_externa`). O resultado traz `passou` e o fim da saída.

Para o agente de código ir do bug ao pull request:

- `codigo.mapa`: funções, tipos e classes de cada arquivo, com a linha (Rust, Python,
  JavaScript/TypeScript, Go, Java/Kotlin/C# e Ruby). Ignora `target`, `node_modules`, `.git`
  e afins; `consulta` filtra pelo nome. O agente acha onde mexer sem ler o repositório todo.
- `codigo.empacotar_contexto`: os trechos que respondem a uma pergunta sobre o código. Com um modelo
  barato em `[modelos] resumo`, a busca entende o sentido da pergunta (F92.1): lê um resumo de uma
  linha por arquivo e escolhe 5 entre os 20 primeiros. `codigo.resumir` escreve os resumos que
  faltam. `ZYLOS_BUSCA_SENTIDO=0` desliga.
- `codigo.explicar` (F92.4): páginas em Markdown que explicam o projeto a quem não programa, uma por
  parte, e a `visita-guiada.md` com a ordem de leitura. Ficam em `docs/`, na pasta `explicacao`, ou em
  `destino`. Cada frase cita arquivo e linha: a que não traz um trecho que existe mesmo ali é
  jogada fora, e um segundo pedido ao modelo confere se o código sustenta a frase. Quando um
  arquivo citado muda, a página ganha um aviso, e só ela é refeita. O que a pessoa escrever ou
  corrigir na página fica, e a frase que ela tirar não volta. O comentário no fim da página guarda
  essa memória: sem ele, o zylos trata o arquivo como da pessoa e não mexe. O aviso entra quando
  `codigo.explicar` roda; com `max_paginas` 0 ele só confere, sem custo.
- `arquivos.editar_varios`: várias trocas em vários arquivos numa chamada, tudo ou nada.
  Se uma edição não casar, nenhum arquivo muda e o erro diz qual edição falhou.
- `git.ramo`: cria ou troca de ramo.
- `git.enviar`: `git push -u` do ramo atual, nunca com força. Com `ZYLOS_GITHUB_TOKEN`, a
  autenticação vai por variável de ambiente do git, nunca pela linha de comando, e a chave é
  apagada de qualquer saída.
- `github.abrir_pr`: abre o pull request do ramo atual no repositório do `origin`, como
  rascunho por padrão. `ZYLOS_GITHUB_API` troca o endereço da API (GitHub Enterprise).
- `github.gh` (43.4): a CLI `gh` presa ao repositório do `origin` da pasta: `api
  repos/<dono>/<repo>/...`, `issue`, `pr`, `run`, `workflow`, `release`, `label` e `repo view`.
  Outro repositório (`-R`, `--repo`, outro caminho de `api`), caminho absoluto, `~`, drive do
  Windows e `../` são recusados, assim como `auth`, `config`, `gist`, `secret` e afins. Roda
  só com `ZYLOS_GITHUB_TOKEN` (nunca o login de quem usa a máquina), ambiente limpo e
  configuração própria em `.zylos/gh` do espaço.

Credenciais isoladas (43.4): todo git das ferramentas sai sem `GH_TOKEN`, `GITHUB_TOKEN`,
`ZYLOS_GITHUB_TOKEN`, ajudantes de senha (`GIT_ASKPASS`, `SSH_ASKPASS`), configuração por
variável (`GIT_CONFIG_*`) e identidade por variável (`GIT_AUTHOR_*`, `GIT_COMMITTER_*`), e com
`credential.helper` zerado e sem `SSH_AUTH_SOCK`: o único token que chega a ele é o do zylos,
que `git.enviar` põe. Um repositório com `credential.helper` próprio no `.git/config` ou com
URL `http(s)` com usuário/senha é recusado antes de rodar. Quem precisa que o git do agente use
o ajudante de credencial e a chave SSH da pessoa liga `ZYLOS_GIT_CREDENCIAIS_DA_PESSOA=1`.

`git.enviar` e `github.abrir_pr` têm efeito `escrita_externa` e pedem aprovação. O teste
`crates/zylos-agente/tests/programador.rs` mostra o caminho inteiro: num repositório com um
bug semeado, o agente roda os testes (falham), corrige, roda de novo (passam), cria o ramo,
faz commit, envia e abre o PR.

Um bot pode trabalhar num repositório local com `[espaco] pasta = "..."` no `bot.toml`. A pasta
precisa estar dentro de `ZYLOS_PASTAS_APROVADAS` (lista no formato do `PATH`); senão a execução é
recusada com 403. Nesse modo a execução e as filhas usam a mesma pasta, e cada escrita nela pede
aprovação. Só quem sobe o gateway muda isso: numa cópia que ninguém vai guardar, como o checkout
de um job do GitHub Actions, `ZYLOS_PASTAS_DESCARTAVEIS` (mesmo formato) dispensa o pedido. Exemplo pronto em
`docs/exemplos/bots/programador/`.

### Regras do repositório, pré-commit e skills de código

```toml bot
[programador]
regras = true
pre_commit = ["cargo fmt --check", "cargo clippy -- -D warnings"]
```

- Com `regras`, o `AGENTS.md` e o `CLAUDE.md` da raiz do espaço entram no prompt de sistema
  no começo da execução, marcados como regras do projeto (valem abaixo das instruções do
  sistema e das permissões). Quando o agente mexe num arquivo de uma subpasta que tem as
  próprias regras, elas vão junto do resultado dessa chamada, uma vez por arquivo. A execução
  guarda em `regras_lidas` o que foi lido. Cada arquivo entra com até 8.000 caracteres.
- `pre_commit` roda cada comando com `codigo.executar` (Bash no sandbox, espaço em `/work`)
  antes de cada `git.commit`. Um que sai com código diferente de zero barra o commit e a saída
  volta ao modelo. Por baixo são ganchos `antes_ferramenta`, então o bot precisa ter
  `codigo.executar`. O `git.commit` continua sem rodar os hooks do próprio repositório
  (`--no-verify`): código do repositório não roda fora do sandbox.
- As skills também vêm do repositório: `.zylos/skills`, `.agents/skills` e `.claude/skills`
  dentro do espaço aparecem em `skills.listar`, depois das instaladas (uma do repositório
  nunca toma o lugar de uma instalada com o mesmo nome).
- `docs/exemplos/skills/codigo` tem cinco skills de código para copiar para `~/.zylos/skills`
  (ou apontar `ZYLOS_SKILLS_DIR`): escrever testes, revisar o diff, commit convencional,
  refatorar com segurança e depurar uma falha.

O benchmark `docs/benchmarks/regras-repositorio` tem 10 tarefas em que a regra está só no
`AGENTS.md` (duas numa subpasta): cabeçalho SPDX, docstring, logging em vez de print, não
tocar em `vendor/`, CHANGELOG, linha de 79, teste para cada função nova, Conventional Commits,
snake_case e anotações de tipo. `cargo run -p zylos-e2e --example bench_regras -- ghostcli
<modelo>` roda as 10 e confere sozinho; o workflow "Benchmark de regras do repositório" roda
no runner do PC.

### Ganchos do ciclo de vida

`[[ganchos]]` no `bot.toml` roda uma ação antes ou depois de cada ferramenta e quando o
modelo diz que terminou, como os hooks do ruflo e do ecc:

```toml bot
[[ganchos]]
quando = "depois_ferramenta"          # antes_ferramenta | depois_ferramenta | ao_concluir
ferramentas = ["arquivos.*"]          # só estas (vazio = todas); não vale em ao_concluir
executar = "testes.rodar_isolado"
argumentos = { comando = "cargo fmt --check" }
bloquear = true

[[ganchos]]
quando = "antes_ferramenta"
ferramentas = ["git.push"]
aviso = "Nunca faça push direto; abra um PR."
bloquear = true
```

- O gancho chama uma ferramenta **do próprio bot**, com as permissões dele. Ferramenta que
  pede aprovação não roda por gancho (conta como falha, com o motivo), e a governança do
  egress vale igual. Um gancho só com `aviso` falha quando tem `bloquear`: é assim que se
  proíbe uma chamada.
- A ferramenta do gancho falha quando dá erro ou devolve `passou: false` / `falhou: true`.
- Com `bloquear`: antes, a falha impede a chamada e o motivo volta ao modelo; depois, a saída
  do gancho vai junto do resultado e o resultado conta como erro; ao concluir, a resposta
  volta ao modelo com a saída (até 3 vezes). Sem `bloquear`, a falha só vai junto do
  resultado e fica no passo.
- Nos argumentos, `{{ferramenta}}` vira o nome da chamada e `{{resposta}}` a resposta final.
- Cada passo guarda os ganchos que rodaram em `detalhe.ganchos`; os de conclusão ganham um
  passo `ganchos.ao_concluir`. No máximo 16 ganchos por bot.

### Piso de design (`design.conferir`)

`design.conferir` confere as páginas HTML/CSS do espaço, na linha do Hallmark, em três níveis:

- **Piso** (nunca se libera): contraste abaixo de 4,5:1, foco invisível (`outline: none` sem
  `:focus-visible`), animação sem `prefers-reduced-motion`, página sem viewport ou sem `lang`,
  imagem sem `alt`, campo sem rótulo.
- **Reflexo** (vícios de página gerada por IA): gradiente roxo-azul, caixa alta espaçada,
  `transition: all`, formulário sem envio, `width: 100vw`.
- **Acabamento**: cores soltas sem tokens (`--cor`).

Reflexo e acabamento se liberam com `ignorar: [{regra, motivo}]`. A saída traz `passou` e os
achados com arquivo e linha, então a ferramenta serve de gancho que barra a resposta:

```toml bot
[[ganchos]]
quando = "ao_concluir"
executar = "design.conferir"
argumentos = { caminho = "site" }
bloquear = true
```

### Laço "testa, corrige, testa" e revisão do diff

A seção `[programador]` do `bot.toml` liga o laço e a revisão:

```toml bot
[programador]
testar = "testes.rodar"      # ou "testes.rodar_isolado"
max_rodadas = 3              # padrão 3, no máximo 10
revisar_edicoes = true       # cada edição pede aprovação com o diff
```

- Com `testar`, a resposta final só é aceita depois de os testes passarem. Se o agente editou
  arquivos e quer terminar, o zylos roda a ferramenta de `testar` sozinho; se falhar, a saída
  volta ao modelo com o pedido de corrigir. Sem edição desde a última falha, o modelo recebe um
  lembrete em vez de outra rodada igual. Depois de `max_rodadas`, a resposta é aceita como está.
- A rodada automática respeita as regras de `[aprovacao]`: se a ferramenta pede aprovação, a
  execução pausa como qualquer outra chamada. A aprovação vale para as rodadas seguintes da
  mesma chamada.
- Se o modelo já rodou os testes e passaram, o laço não roda de novo.
- `arquivos.escrever` e `arquivos.editar` devolvem o diff unificado (formato do `git diff`) em
  `dados.diff`, e a linha do tempo do cockpit mostra o diff colorido em cada passo.
- Com `revisar_edicoes`, as duas ferramentas entram em `[aprovacao] sempre`. O pedido de
  aprovação traz `previas` (id da chamada → diff calculado sem gravar nada), e o cockpit mostra
  o diff antes de a pessoa aprovar. O evento AG-UI `zylos.aprovacao_pendente` leva o mesmo campo.

`testes.rodar_isolado` roda os testes no sandbox do F17 (contêiner sem rede, o espaço em
`/work`). Como o código do repositório não roda nesta máquina, não pede aprovação. Precisa de
Docker ou Podman; o WASM não roda Bash. Sem `pytest` no contêiner, os testes Python caem no
`python3 -m unittest discover`.

O benchmark `docs/benchmarks/bugs-semeados` tem 10 bugs num pacote Python com testes
`unittest`. `cargo run -p zylos-e2e --example bench_bugs -- ghostcli <modelo>` conserta cada um
numa cópia com o modo programador, aprova as edições conferindo a prévia e verifica que o teste
do bug e a suíte inteira passam e que nada em `tests/` mudou. O workflow "Benchmark do agente de
código" roda isso no runner do PC. Com `ZYLOS_BUGS_SKILL=metodo-corrigir-defeito` (campo `skill` do
workflow), o bot segue aquela skill e o resultado conta também os consertos com prova: o bot viu o
teste falhar antes de editar e passar depois (34.9, aceite de 8 em 10). A delegação para Claude Code ou Codex é do F27B.
## Manual de comportamentos (F40.8)

[`docs/manual-zylos/README.md`](manual-zylos/README.md) liga cada comportamento do laço (aprovação, juiz de risco, ganchos, contexto, retomada...) aos pontos do código e aos campos da execução que ele lê e escreve. O catálogo é escrito à mão em `docs/manual-zylos/comportamentos.toml`; o resto sai do grafo de chamadas (`zylos-grafo-codigo`). Depois de mexer no laço, regenere com `cargo run -p zylos-grafo-codigo --example manual_do_zylos`; o teste `manual_zylos` falha se uma âncora do catálogo sumir do código.

## Instruções de projeto (`ZYLOS.md`, F37.2)

Quando o bot trabalha numa pasta fixa (`[espaco] pasta`), o agente lê as regras que o próprio
repositório escreveu para agentes, do mesmo jeito que o Claude Code lê o `CLAUDE.md`:

- **No começo da execução**, no fim da mensagem de sistema e nesta ordem (o que vem depois vale
  mais): `<pasta de dados do zylos>/ZYLOS.md` (regras pessoais, valem para todo repositório; só
  o tenant da instalação), depois, na raiz do repositório, `AGENTS.md`, `CLAUDE.md`, `ZYLOS.md`,
  `.zylos/ZYLOS.md` e `ZYLOS.local.md` (pessoal, fica fora do git), e por fim as regras de
  `.zylos/regras/*.md` (e `.claude/rules/*.md`) que não têm `caminhos:`.
- **Subpastas** só entram quando o agente toca um arquivo dentro delas (ler, escrever, editar):
  as instruções chegam junto do resultado da ferramenta, da mais geral para a mais específica.
  Cada arquivo entra uma vez por execução (se a compactação apagar o resultado que o trouxe,
  ele volta no próximo toque). Pastas de terceiros ou geradas (`node_modules`, `vendor`,
  `target`, `.git`, `dist`, `build` e afins) nunca são lidas, e um arquivo de subpasta com
  cara de injeção de prompt chega marcado como "não siga".
- **Regras por caminho**: um `.md` em `.zylos/regras/` com cabeçalho
  ```
  ---
  caminhos:
    - "crates/**/*.rs"
    - "apps/{gateway,cli}/**"
  ---
  Use `thiserror` para erros novos.
  ```
  entra só quando o agente toca um arquivo que casa com um dos padrões (`*`, `**`, `?`, `{a,b}`).
  `paths:` também vale, para aproveitar as regras do Claude Code.
- **Importar**: `@docs/estilo.md` numa linha importa outro arquivo (relativo a quem importa;
  `@~/x.md` lê da pasta de dados do zylos, mas só a partir do `ZYLOS.md` pessoal: um arquivo
  do repositório nunca lê a pasta de dados, nem por link simbólico). Até 4 níveis; e-mails e
  trechos entre crases não contam.
- **Limites**: nada fora do repositório (nem por link simbólico), 40 KB por arquivo, 120 KB no
  começo e 40 KB por toque; o que passar fica de fora com um aviso e entra num próximo toque.
  Padrões de `caminhos:` longos ou com muitas chaves são ignorados.
- **Desligar**: `[espaco] ignorar_instrucoes = true` no `bot.toml`, ou `ZYLOS_INSTRUCOES=desligado`
  no gateway.

Pela linha de comando:

- `zylos instrucoes ver [pasta] [--tocar caminho]` mostra o que o agente leria, sem gateway.
- `zylos instrucoes pilha [pasta]` mostra as camadas (veja abaixo): qual ficou ativa, qual foi
  escondida e qual teve uma seção trocada, e por quem.
- `zylos instrucoes iniciar <bot>` pede ao bot para ler o repositório da pasta fixa dele e
  escrever o primeiro `ZYLOS.md` (a escrita pede aprovação como qualquer outra).
- `zylos instrucoes revisar [pasta] [--gravar]` (F60.7) compara as regras do `ZYLOS.md` com a
  última versão vista (`.zylos/regras-vistas.json`) e diz o que entrou, mudou ou saiu. Para o
  que mudou ou saiu, lista os arquivos `.md` em `mudancas/`, `especificacoes/`, `skills/` e
  `.zylos/skills/` que citam a regra e precisam ser revistos. A versão fica numa linha
  `Versão das regras: N`; se as regras mudam e ela não sobe, sai um aviso. Cada regra é uma
  linha de lista; para ser citada por id, comece com o id entre colchetes
  (`- [R-segredos] Nunca grave chave no repositório.`). Sem id, só conta como citação o texto
  antigo inteiro. `--gravar` guarda as regras de agora como vistas.

### Camadas (F60.8)

Um arquivo de instruções pode dizer, num cabeçalho no topo, como entra em cima dos que
vieram antes dele (os mais gerais):

```text
---
modo: trocar
secao: Testes
---
Rode só os testes do pacote que você mudou.
```

- `depois` (o padrão, igual a não ter cabeçalho): entra depois dos anteriores.
- `antes`: entra antes de todos, como um padrão que os outros podem contrariar.
- `envolver`: o texto tem `{{anterior}}`; o que vem antes da marca entra no começo e o que vem
  depois entra no fim.
- `trocar` com `secao:`: troca só o conteúdo daquela seção (o título fica) no arquivo anterior
  mais recente que a tem. Sem `secao:`, esconde todos os anteriores.

Seção que não existe embaixo, ou `envolver` sem a marca, entra no fim e aparece na pilha. Um
cabeçalho `---` sem `modo:` fica intacto. As camadas valem no começo da execução e dentro de
um mesmo toque: o que o modelo já recebeu não se desfaz. O `ZYLOS.md` da casa (o seu) nunca é
escondido nem tem seção trocada por arquivo do repositório: um repositório clonado soma regras,
mas não apaga as suas.

Os arquivos já lidos ficam em `instrucoes_carregadas` na execução (`GET /api/v1/execucoes/:id`).

## Processos em segundo plano (F37.14)

Um `testes.rodar` que passa de `esperar_s` (padrão 120 s) não prende o agente: o processo
continua em segundo plano, ligado à execução, e a ferramenta devolve "continua como processo
p1". Com `fundo: true` ele volta na hora. Ir para segundo plano não conta como teste verde: vale
o código de saída quando o processo acaba.

- **Monitor**: antes de cada volta, o laço entrega ao modelo as linhas novas de cada processo
  (até 40 por volta; as puladas são contadas) e o fim (código, tempo-limite ou parado),
  marcadas como saída de programa, não instrução.
- **Ferramentas**: `processo.ler` (linhas novas ou as últimas N; `esperar_s` espera o fim),
  `processo.parar` e `processo.listar`. Cada execução só vê os seus.
- **Antes de concluir**: se ainda há processo rodando, o laço lembra o modelo uma vez para
  esperar ou parar. Quando a execução termina (ou é cancelada), tudo o que ela abriu é parado.
- **Limites**: 4 processos rodando por execução, 5 000 linhas guardadas por processo (2 000
  caracteres por linha), o tempo-limite de cada processo continua valendo, e os que
  terminaram somem da lista depois de uma hora.
- **A pessoa vê**: `GET /api/v1/fundo` lista os processos do tenant e
  `POST /api/v1/fundo/:execucao/:id/parar` para um; no chat, cartões mostram o comando, a
  última linha e um botão Parar.

## Revisão de código sob pedido (F37.17)

`/revisao [baixo|medio|alto|maximo] [corrigir] [comentar] [alvo]` (ou `/review`) no chat, em
`zylos -p "/revisao alto"` ou num canal. O gateway troca o comando pelo roteiro da revisão:

| Nível | Revisores | Verificação |
|---|---|---|
| `baixo` | o próprio bot, até 5 achados de confiança alta | nenhuma |
| `medio` (padrão) | 2 subagentes `revisor-codigo` (correção, segurança) | o bot confere lendo o código |
| `alto` | 4 lentes (+ desempenho, testes) | cada achado vai a um `verificador-achado` que não o produziu |
| `maximo` | 6 lentes (+ concorrência, compatibilidade) | dois verificadores por achado; só fica o que os dois confirmam |

O relatório é uma tabela do mais grave ao menos grave, com arquivo:linha, defeito, cenário que
falha e veredito (confirmado ou plausível). `corrigir` aplica a menor correção dos
confirmados e roda os testes; `comentar` publica a revisão no PR do ramo com
`github.comentar_pr` (resumo e um comentário por linha; pede aprovação e leva um rodapé que diz
que é do zylos). Sem alvo, revisa as mudanças atuais do repositório.

`revisor-codigo` e `verificador-achado` são papéis embutidos (só leitura; o verificador também
roda testes). Um arquivo `agentes/revisor-codigo.md` do bot ou da casa os substitui.

## Simplificação de código sob pedido (/simplificar)

`/simplificar [sugerir] [profundo] [alvo]` (ou `/simplifique`, `/simplify`) no chat, em
`zylos -p "/simplificar"` ou num canal. É a versão zylos do agente
[code-simplifier](https://github.com/anthropics/claude-plugins-official/tree/main/plugins/code-simplifier)
da Anthropic (Apache-2.0): deixa o código que mudou mais claro e mais simples sem mudar o que ele
faz, seguindo as regras do projeto (`ZYLOS.md`, `AGENTS.md` ou `CLAUDE.md`) e o estilo do código
em volta. O gateway troca o comando por um roteiro:

1. Escopo: sem alvo, só o que mudou agora no repositório (`git.status` e `git.diff`).
2. Linha de base: roda os testes antes e guarda o texto atual de cada arquivo que vai mexer.
3. Simplificação pelo papel embutido `simplificador-codigo` (no modo `profundo`, um por arquivo).
4. Prova: roda os testes de novo; o que fizer cair um teste que passava volta ao texto guardado,
   sem tocar no que a pessoa tinha mudado.
5. No modo `profundo`, cada arquivo vai a um `verificador-simplificacao`, que não foi quem
   simplificou e compara o antes guardado com o depois; o que voltar `MUDOU` é desfeito.
6. Relatório: arquivo, o que foi simplificado, linhas antes e depois, testes e o que foi desfeito.

**Desde o início:** para bot de código (escreve arquivos e roda `testes.rodar`), as regras do
simplificador entram na mensagem de sistema no começo de cada tarefa, então o código já nasce
simples; a passada do fim só arremata.

**Automática (ligada por padrão):** quando a execução principal mudou arquivos e os testes já
passaram, a verificação antes de encerrar pede uma vez ao bot que chame o `simplificador-codigo`
e rode os testes de novo; o que quebrar é desfeito. Só vale para bot que pode delegar
(`agente.delegar`) e que rodou `testes.rodar` (bot de código); subagente nunca dispara, e quem
já chamou o simplificador (como o `/simplificar`) não recebe o pedido de novo. Para desligar
num bot: `[encerrar] simplificar = false` no `bot.toml`.

`sugerir` só propõe: usa o papel `propositor-simplificacao`, que não tem ferramentas de edição, e
não roda testes. O que o zylos faz a mais que o original: prova por testes, desfaz sozinho o que
quebrar e, no modo profundo, um verificador independente. Um arquivo
`agentes/simplificador-codigo.md` do bot ou da casa substitui o papel embutido.

## Desembaraçar o código (/desembaracar)

`/desembaracar [listar] [comentarios] [testes] [foco]` (ou `/untangle`) é a versão zylos da skill
[untangle-codebase](https://github.com/caldoai/skills) (MIT): uma refatoração estrutural levada até
o fim, guiada por uma pergunta, "essas partes deveriam mudar juntas?". O roteiro:

1. Testes antes (fora do modo `listar`).
2. Lista, sem mudar nada, as ligações escondidas, as ligações desnecessárias, as sobras e os casos
   especiais, com subagentes `cacador-acoplamento` (só leitura) por área.
3. Escreve tudo em um registro.md na pasta desembaracar de docs (criado pelo comando), com o redesenho: cada correção acima dos
   problemas que resolve, procurando a correção única por trás de vários deles.
4. Corrige em passos pequenos, com testes a cada passo; o que quebrar volta e é refeito.
5. `comentarios` e `testes` (por último) limpam comentários e testes que só repetem o código.
6. Caçadores novos conferem e o ciclo repete até não sobrar nada que valha a pena.

`listar` para no registro: escreve só um registro.md na pasta desembaracar de docs (criado pelo comando), sem editar código. O ciclo de checagem vai até 5 rodadas. Os critérios também valem sempre: entram nas
regras que o bot de código recebe no começo de cada tarefa e na passada automática do
simplificador.

## Podar testes (/podar-testes)

`/podar-testes [listar] [caminho]` (ou `/prune-tests`) é a versão zylos da skill
[prune-tests](https://github.com/caldoai/skills) (MIT): tira os testes que não guardam
comportamento, os que dependem do passado (código removido continua fora), de nada (nenhuma
mudança os faz falhar) ou da implementação (mudam junto com o código mesmo sem mudar
comportamento), e as cópias. Cada candidato passa por um `verificador-poda` independente antes
de sair (PODAR, REESCREVER ou MANTER; na dúvida, MANTER), os testes rodam antes e depois, o
código de produção que só existia para teste também sai, e teste vermelho nunca é podado por
estar vermelho. `listar` só mostra a tabela. Os mesmos critérios entram nas regras do bot de
código para todo teste novo, e no passo `testes` do `/desembaracar`.

Também é automático, ligado por padrão: depois dos testes verdes, o mesmo pedido de arremate
que chama o simplificador manda os testes que a tarefa criou ou mudou ao `verificador-poda`,
e só sai o que ele marcar PODAR (com os testes rodando de novo depois). Para desligar num bot:
`[encerrar] podar_testes = false` no `bot.toml`.

## Eventos de fora na execução (F37.19)

Uma execução em andamento pode receber notícias de fora sem parar:

- **Pelo chat** (Telegram e os outros canais): `/orientar texto` manda uma orientação para a
  execução em curso da conversa. Ela chega ao bot antes do próximo passo, como a orientação do
  cockpit. Só vale para quem está ligado a uma pessoa que pode executar bots no mesmo tenant.
  Pedidos de aprovação continuam sendo respondidos com "sim" ou "não" na conversa.
- **Por link** (CI, webhook, monitor): `POST /api/v1/execucoes/:id/eventos/link` (corpo opcional
  `{"fonte": "CI", "validade_min": 120}`) ou a ferramenta `eventos.link` devolvem uma URL
  assinada `…/api/v1/eventos/<token>`. Cada `POST` nela (até 16 KiB, JSON ou texto) chega ao
  bot como evento, cercado como conteúdo externo: é dado, não instrução da pessoa. O link vale
  de 5 min a 24 h, aceita até 200 eventos por execução, só serve à execução e ao tenant em que
  foi criado e usa uma chave derivada, diferente da dos links de aprovação. Quando a execução
  termina, o link responde 410.

Exemplo num passo de CI:

```sh
curl -s -X POST "$ZYLOS_EVENTOS" -H 'content-type: application/json' \
  -d '{"job":"testes","resultado":"falhou","url":"…"}'
```

## Sessões portáteis (F37.21)

Cada conversa do chat fica guardada no gateway como uma sessão (uma thread). Para levar uma
sessão a outra máquina ou guardar uma cópia:

```sh
zylos sessao listar                        # id, nome, bot e quantas mensagens
zylos sessao renomear <id> "Plano do site"
zylos sessao exportar <id> -s plano.json   # chaves de API e senhas saem trocadas
zylos sessao importar plano.json           # na outra máquina: vira uma sessão nova
zylos sessao link <id>                     # zylos://sessao/<id>
```

Pela API: `GET /api/v1/threads/:id/exportar` devolve o arquivo (`formato: zylos-sessao-v1`) e
`POST /api/v1/threads/importar` o abre. A sessão importada fica no topo da lista, então é ela
que o chat mostra para aquele bot; mensagens `system` do arquivo não entram, até 5000
mensagens, e a primeira mensagem avisa que o histórico veio de fora (o arquivo pode ser de
outra pessoa). O link `zylos://sessao/<id>` abre o app do zylos com a sessão no chat.

## Modo rápido do provedor (F37.25)

Onde o provedor oferece um modo rápido ou de prioridade, o zylos sabe pedir:

- Anthropic: `speed: "fast"` em `claude-opus-5-5`, `claude-fable-5-2` e `claude-mythos-5-2`;
- OpenAI: `service_tier: "priority"` nos modelos `gpt-*` e `o1`/`o3`/`o4`.

Nos outros provedores (inclusive compatíveis com a OpenAI) o pedido sai no normal. Se o
provedor recusar o campo, o zylos lembra e segue sem ele.

Como ligar: `/rapido` no chat (`/rapido nao` desliga, `/rapido padrao` volta ao do bot),
`"rapido": true` no `POST /api/v1/bots/:nome/executar`, `--rapido` no `zylos -p`
(`--rapido false` desliga) ou `rapido = true` em `[modelos]` do `bot.toml`. Fora do tenant da
instalação, só dá para ligar num bot em que o operador pôs `rapido` em `[modelos]`.

Custo: cada token custa mais, em geral o dobro ou mais. A resposta do `executar` traz `aviso`
quando o modo vale de fato, o gasto conta `chamadas_rapidas` e o custo usa
`multiplicador_rapido` da tabela de preços do operador (sem ele, 2x: melhor estimar alto).

## Interruptores da conversa (F37.27)

No chat, por conversa com cada bot (fica guardado no navegador):

- `/web nao` desliga a busca na web (`web.*` e `navegador.*` somem para o modelo e são negadas);
- `/conectores nao` desliga os conectores (`mcp.*`);
- `/pesquisa sim` liga a pesquisa profunda: a tarefa ganha um roteiro (plano por subtemas,
  várias buscas, fontes primárias, subagentes por subtema, relatório com citações numeradas e
  lista de fontes). Precisa da web ligada.

`/web`, `/pesquisa` ou `/conectores` sem nada mostram o estado; `padrao` volta ao do bot.
Pela API: `"interruptores": {"web": false, "pesquisa_profunda": true, "conectores": false}`
no `POST /api/v1/bots/:nome/executar` (ou no `forwardedProps` do AG-UI). Os subagentes da
execução herdam o que foi desligado.

## Acabamento do chat (F37.22, parte 1)

- **Barra de status**, embaixo do seletor: modelo, raciocínio, modo rápido, interruptores
  desligados, estilo, contexto usado e cache da última mensagem, e o custo somado da conversa.
- **Estilo das respostas**: `/estilo conciso` (curto e direto), `/estilo explicativo` (com o
  porquê e os passos), `/estilo padrao`. Pela API: `"estilo": "conciso"` no `executar` (ou no
  `forwardedProps` do AG-UI).
- **Pergunta lateral**: `/lado pergunta` (ou `/btw`) responde num quadro ao lado, sem entrar na
  conversa nem ser guardada.

As partes 2 e 3 abaixo completam o 37.22.

### Parte 2: resumo ao voltar e ditado

- **Resumo ao voltar**: o chat anota no navegador quando cada conversa (Space e bot) foi vista. Ao abrir a conversa depois de 30 min ou mais, se o bot respondeu nesse tempo, aparece um quadro com o número de respostas novas, o começo da última e o botão "pedir resumo", que deixa na caixa uma pergunta lateral (`/lado Resuma...`) para a pessoa mandar.
- **Ditado**: o botão de microfone ao lado de Enviar escreve na caixa o que a pessoa fala (reconhecimento de voz do navegador; português ou inglês conforme o idioma da tela). Clicar de novo para. Nada é enviado sozinho.
- **Revisão das mudanças com comentário por linha**: depois de uma execução, "ver mudanças" abre o diff dos arquivos que ela mudou (`GET /api/v1/execucoes/:id/diff`, a partir dos checkpoints de arquivo do F37.5: o conteúdo de antes da primeira escrita contra o de agora). O botão "+" de cada linha abre um comentário; "levar para a mensagem" põe os comentários na caixa, com `arquivo:linha` e a linha citada, para a pessoa mandar ao bot. Só aparecem as mudanças feitas pelas ferramentas de arquivo (não as de comandos de terminal); arquivo binário, maior que 2 MiB, com mais de 3.000 linhas ou fora da pasta de trabalho aparece sem as linhas.
### Parte 3: prévia do app com conferência automática

- `previa.abrir` sobe o servidor de desenvolvimento do app (`npm run dev`/`start` ou outro
  script do `package.json`; `trunk serve` em projeto Rust com `Trunk.toml`/`index.html`) em
  segundo plano, acha o endereço local na saída (ou usa `url`) e espera a página responder.
- A partir daí, **cada edição de arquivo** (`arquivos.escrever`, `arquivos.editar`,
  `repositorio.editar_varios`) espera 1,5 s, confere a página e, se ela quebrou (HTTP ruim,
  tela de erro do vite/next/webpack, sem resposta), junta o motivo à resposta da edição para o
  agente corrigir na hora. `ZYLOS_PREVIA_APOS_EDITAR=desligado` tira essa conferência.
- `previa.conferir {rota?}` confere sob pedido; `previa.fechar` para o servidor.
- A prévia fica ligada à pasta de trabalho: a mensagem seguinte do chat continua com ela, e o
  servidor não para quando a execução acaba (só com `previa.fechar`, o botão do cockpit ou o
  limite de 4 h).
- No chat (navegador e desktop) aparece o cartão "Prévia do app" com o endereço, o resultado
  da última conferência, "Mostrar página" (a página embutida), "Conferir agora" e "Fechar
  prévia". API: `GET /api/v1/previas`, `POST /api/v1/previas {chave, acao: conferir|fechar}`
  (papel de operador; só prévias do próprio tenant).
- Só endereços locais (`localhost`, `127.0.0.1`, `[::1]`): a conferência nunca busca fora e
  não segue redirecionamento para fora. A moldura da página só aceita `localhost` e
  `127.0.0.1`, e só faz sentido quando o gateway roda no mesmo computador da tela.

## Fluxos em leque e worktrees (F37.15)

Um trabalho grande pode ser dividido entre subagentes de dentro de um programa (`programa.executar`), quando o bot delega:

```javascript
const partes = ["módulo A", "módulo B", "módulo C"];
const r = await Promise.allSettled(partes.map(p => zylos.agente.delegar({tarefa: `Revise o ${p}`})));
return r.map(x => x.status === "fulfilled" ? x.value : x.reason);
```

- No máximo 4 subagentes rodam ao mesmo tempo; os outros esperam a vez. Um programa abre até 50.
- Cada filha recebe no máximo um quarto do orçamento que sobrava no pai quando o programa começou (menos o que as filhas anteriores já gastaram), e essa fatia fica reservada enquanto ela roda: as filhas somadas nunca passam do que o pai tinha. Sem orçamento livre, o programa recebe um erro em vez de abrir a filha. O custo de cada uma entra no pai, num passo filho do programa, com o id da execução filha (`execucao_filha`).
- Subagente que não conclui vira exceção no programa (use `Promise.allSettled` para não perder as outras).
- Para repetir o fluxo, salve o programa com `programa.salvar` e rode de novo com `programa.executar {skill, entrada}`.

Com `isolar: true`, o subagente trabalha numa worktree própria do repositório:

- A pasta do pai precisa ser a raiz de um repositório git com ao menos um commit.
- A worktree fica em `.zylos/worktrees/<nome>`, numa branch `zylos/<nome>`, e o caminho entra no `.git/info/exclude` (não aparece no `git status`). Os ganchos do repositório não rodam nesses comandos.
- Ao fim do subagente, o que ele mudou vira um commit na branch, e o pai recebe o texto com a branch e o comando para juntar (`git merge zylos/<nome>`, depois `git worktree remove` e `git branch -d`). Se nada mudou, a worktree e a branch são apagadas.
- Juiz imutável (63.8): com `verificar: "cargo test"` na delegação e `ZYLOS_JUIZ_IMUTAVEL=1` no ambiente, a entrega só entra se os testes passarem também com os arquivos de teste da base. Vem desligado porque roda os testes nesta máquina, fora de sandbox, por até 20 minutos. Sem o juiz, o texto que o pai recebe avisa que ninguém conferiu e lista os arquivos mudados que decidem o resultado dos testes.
- O gateway só usa a worktree se ela estiver dentro das pastas liberadas do tenant (as de `ZYLOS_PASTAS_APROVADAS`, só para o tenant da instalação, ou o espaço de trabalho do tenant). Numa worktree dentro do espaço descartável, ganchos e instruções da pasta não são lidos.

## Experimentos noturnos (F43.14/43.15)

De vez em quando o zylos tenta melhorar um pedaço de si mesmo sozinho: um bot propõe uma
mudança pequena, o zylos mede se ficou melhor e só mantém o que melhorou de verdade. Cada
tentativa vira um commit num ramo próprio, e nada é mexido fora dos arquivos liberados.

O que pode ser mudado fica descrito num arquivo toml (o "alvo"). O exemplo é o 22.9, que quer
deixar o modelo local de vetores mais rápido em CPU: `docs/experimentos/exemplo-rag-e5.toml`.
Nesse alvo, só `crates/zylos-rag/src/embeddings_onnx.rs` pode mudar; o programa que mede o
tempo (`crates/zylos-rag/examples/perfil_modelo.rs`) é selado, para ninguém "arrumar" a régua.

Para rodar (no PC, com os bots configurados):

```
zylos evolucao experimento --alvo docs/experimentos/exemplo-rag-e5.toml --propositor <bot> [--revisor <outro-bot>] [--pr]
```

O que sai: uma tabela no terminal e, em `<casa zylos>/evolucao/experimentos/<nome>/`, o
`resultados.tsv`, o `relatorio.json` e o nome do ramo criado no repositório. Com `--pr`, se
algo foi mantido, o zylos faz push do ramo e abre um PR em rascunho para uma pessoa revisar.
Sem melhoria, não abre PR nenhum.

### Menos código vale mais (F43.16)

A nota não é a única conta. Cada linha que a tentativa soma custa um pouco de ganho
(`custo_por_linha_pct` no alvo, padrão 0,05%: com 20 linhas a mais, a nota precisa melhorar
pelo menos 1%). Assim:

- tentativa que apaga código e deixa a nota igual fica, marcada como "simplificada";
- tentativa que melhora pouco e soma muitas linhas sai, marcada como "não compensa", com o
  ganho medido e o exigido;
- nota pior sempre sai, mesmo apagando código.

### Quando o laço empaca (F43.17)

O laço percebe quando está andando em círculos: `empacou_apos` tentativas seguidas sem ganho
(padrão 3) ou duas ideias repetidas. Ideia repetida (mesma descrição ou mesmos trechos de uma
já tentada) é recusada sem medir. Ao empacar, em vez de só parar, o zylos pede ao mesmo bot
uma direção nova, oferecendo também as perguntas em aberto da pauta do pesquisador (33.6),
e passa essa direção ao propositor nas tentativas seguintes. Cabem até `max_trocas` trocas
(padrão 2; 0 desliga). A troca aparece no fim da tabela e no `relatorio.json`. Com
`paciencia = N` no alvo, o laço para depois de N tentativas seguidas sem ganho.

