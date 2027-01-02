# Runbook: memória, fatos, perfil, notas, sincronização (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-evolucao`, `crates/zylos-fatos`, `crates/zylos-agente`, `crates/zylos-ferramentas`, `crates/zylos-memory-system`, `crates/zylos-decisor`, `apps/zylos-gateway`

## 1. O que é

A memória do zylos guarda o que o bot aprendeu sobre você e sobre o projeto, para não precisar
repetir tudo a cada conversa. Ela tem camadas: o rastro bruto da conversa, as memórias curtas
que o revisor extrai, os fatos do projeto com ciclo de vida, o perfil estável da pessoa e o
grafo de fatos com tempo. Cada camada tem uma regra própria de quando gravar, quando esquecer
e quando mostrar ao modelo.

A memória é por bot e por pessoa (tenant). Em conversa de canal ou de projeto, a barreira de
vazamento (35.6) separa os escopos: um bot só vê o que é do seu escopo, e o resto fica retido
até uma pessoa aprovar a liberação. Senhas e chaves são mascaradas antes de ficarem salvas.

## 2. Nível Júnior: passo a passo

Para guardar um fato, fale com o bot no chat ou no cockpit. Diga o fato de forma clara, por
exemplo: "prefiro Python" ou "meu fuso é o de Brasília". O revisor (33.2) lê a conversa
depois que ela termina e guarda o que vale a pena.

Para ver o que o bot guardou, abra o cockpit e confira a memória do bot. Se algo estiver
errado, corrija no cockpit: o arquivo de memória é texto puro e pode ser lido e corrigido
pela pessoa.

Para esquecer um fato do projeto, use o cockpit ou peça ao bot para esquecer. Um fato
esquecido pela pessoa não volta.

Para procurar uma frase antiga, use a busca de conversas do cockpit. Ela mostra o projeto, a
data e o caminho até a mensagem. Se a busca não achar nada, confira se a conversa já
terminou e se o gateway está rodando.

Se o bot repetir um fato que você já recusou, diga "não, é assim" ou "não quero isso de novo".
O revisor guarda a correção e a ideia recusada não volta.

Se algo não aparecer, pare e peça ajuda. Não apague arquivos à mão sem anotar o que fez.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos da CLI

| Comando | Para que serve |
|---|---|
| `zylos-cli evolucao sessoes` | Lê as sessões do Claude Code e do Codex desta máquina e vira cada memória ou skill achada numa proposta para aprovar uma a uma |
| `zylos-cli evolucao propostas` | Mostra as propostas, pendentes primeiro |
| `zylos-cli evolucao aprovar <ID>` | Aplica uma proposta pendente |
| `zylos-cli evolucao rejeitar <ID>` | Rejeita uma proposta pendente |
| `zylos-cli evolucao historico` | Mostra os últimos commits do conhecimento |
| `zylos-cli evolucao resumo` | Resumo de um dia: o que mudou sozinho, o que espera aprovação, gasto |
| `zylos-cli decisor exportar --saida <SAIDA>` | Exporta os exemplos de treino em `treino.jsonl`, `validacao.jsonl` e `manifesto.json` |
| `zylos-cli decisor portao` | Julga os casos gravados contra as regras do portão |
| `zylos-cli rastros trajetorias` | As execuções concluídas como dados de ajuste fino |
| `zylos-cli rastros ver <ID>` | Os spans de uma execução |
| `zylos-cli sessao listar` | Lista as sessões guardadas no gateway |
| `zylos-cli sessao exportar <ID>` | Exporta a sessão num arquivo JSON, com chaves e senhas trocadas |
| `zylos-cli sessao importar <ARQUIVO>` | Importa um arquivo exportado como sessão nova |

### Variáveis de ambiente

| Variável | Para que serve |
|---|---|
| `ZYLOS_BARREIRA_MEMORIA` | `0` desliga a barreira entre projetos e canais |
| `ZYLOS_F52_FATOS` | `1` liga o bloco de fatos do projeto no início da execução |
| `ZYLOS_F39_GRAFO` | Liga o grafo de fatos bitemporal |
| `ZYLOS_BUSCA_CONVERSAS_DB` | Caminho do banco do índice de busca de conversas |
| `ZYLOS_EXIGIR_MODELO` | Exige o modelo local de busca por significado |
| `ZYLOS_MEMORIA_DIR` | Pasta da memória do bot |
| `ZYLOS_CURADOR_HORA` | Hora do curador de memória e skills |

### Rotas do gateway

| Rota | Para que serve |
|---|---|
| `GET /api/v1/fatos/:bot` | Fatos do projeto que a F52 aprendeu para o bot |
| `DELETE /api/v1/fatos/:bot/:id` | Esquece um fato; ele não é reaprendido |
| `GET /api/v1/fatos/:bot/historico?as_of=` | Fatos que valem agora ou que valiam no instante pedido |
| `GET /api/v1/conversas/buscar?q=...&limite=20` | Busca uma frase antiga, sem diferença de acento |
| `GET /api/v1/execucoes/:id/rastro` | Spans da execução |
| `GET /api/v1/execucoes/:id/economia` | Bytes produzidos e enviados por ferramenta |

### Ferramentas do bot

| Ferramenta | Para que serve |
|---|---|
| `memoria.lembrar` | Guarda um fato |
| `memoria.buscar` | Procura por palavras ou por significado |
| `memoria.esquecer` | Apaga uma lembrança |
| `memoria.liberar` | Libera uma memória retida pela barreira, com aprovação de uma pessoa |

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O bot não lembra um fato dito na conversa | A conversa ainda não terminou ou o revisor não achou sinal | Espere o fim da conversa e diga de novo, com "lembre" ou "prefiro" |
| O bot mostra um fato de outro projeto | A barreira está desligada ou a memória foi liberada | Confira `ZYLOS_BARREIRA_MEMORIA` e use `memoria.liberar` só com aprovação |
| Uma senha aparece na memória | A nota foi escrita antes da máscara ou sem passar pelo revisor | Confira a nota no cockpit e corrija; a gravação nova já sai mascarada |
| A busca de conversas não acha a frase | A fonte ainda não mudou ou a conversa não terminou | Espere a próxima busca; o índice só relê as fontes que mudaram |
| Um fato esquecido volta | O fato foi esquecido por outro caminho, não pela pessoa | Use `DELETE /api/v1/fatos/:bot/:id` |
| A memória fica vazia depois de reiniciar | A pasta de dados mudou | Confira `ZYLOS_MEMORIA_DIR` |

## 4. Nível Sênior: decisões, limites e riscos

A memória é versionada em git e o curador só mexe nas skills que a evolução escreveu. Skills
da pessoa e de fora nunca são tocadas. O curador roda quando o zylos está ocioso há 2 horas
e no máximo uma vez a cada 7 dias. Uma skill madura sem uso há 14 dias fica "parada"; sem
uso e sem vista há 30 dias é arquivada em `arquivo/skills/<nome>`, num commit. Nada é apagado.

O revisor (33.2) grava o rastro bruto sempre, mas só chama o modelo quando há sinal: correção,
preferência ou pedido para lembrar. Sem saldo no orçamento, grava só o bruto. Memória e
skill própria são nível 1 de autonomia; o resto vira proposta.

O formato de memória é uma linha por memória, com tipo e confiança, e recibo apontando a fala
da pessoa. Na leitura, o recibo é conferido de novo contra o rastro bruto; recibo que não
bate deixa a linha fora do prompt. O limite do prompt de memória é 4.000 caracteres.

A barreira (35.6) etiqueta cada gravação com o escopo da conversa. O modelo recebe só um
aviso com os ids das memórias retidas. Sem escopo, no cockpit, o dono vê tudo.

A força da memória (61.4) cai com o tempo sem uso e sobe quando é usada. Abaixo de 0,25 ela
fica arquivada, fora da busca normal e do prompt, sem ser apagada. Quando um fato novo
substitui um antigo, o antigo vai para o histórico com as provas.

Os fatos do projeto (52.1) nascem candidatos, viram ativos depois de confirmações de
execuções diferentes e são aposentados pela contradição. Só entram no contexto até 4 fatos
e 150 tokens. O portão exige que o fato evite desperdício em pelo menos 40% das execuções
pertinentes, depois de 4.

O perfil (F39.16) só adiciona, atualiza ou descarta, com proveniência da execução e do
passo. Segredos e senhas são recusados. A avaliação usa 20 conversas sintéticas.

O grafo de fatos (F39.62) é bitemporal e responde "o que era verdade naquele momento". A
consulta `em(as_of)` responde o estado em um instante específico.

O ginásio de memória (F39.4) treina as políticas num ambiente controlado, sem modelos nem
rede. O padrão foi 0,90 e o melhor candidato 0,947. Em caso de empate, o padrão é mantido.

O registro de decisões (77.3) grava uma linha JSON por dia, com estado mascarado, e separa
treino de validação pelo hash do id.

Riscos: o classificador de tipo usa só regras fixas e pode errar frases ambíguas. A busca
por significado depende do modelo local `multilingual-e5-small`. A memória experiencial
depende de `memoria.lembrar` e `memoria.buscar` estarem no bot. O curador de skills não
arquiva uma skill lida mas não chamada.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 32.6 | Aprendizado em segundo plano e curador de memória e skills (memória versionada em git) | `coordenador::volta_noturna`; 33.3 absorve a 32.6 |
| 35.6 | Barreira de vazamento de memória entre projetos e canais | `crates/zylos-agente/src/barreira_memoria.rs` |
| 33.2 | Revisor de memória depois de cada conversa, em três camadas (34.20) | `zylos_evolucao::revisor` e `memoria` |
| 38.7 | Ideia vetada não volta: consultar `EstadoProposta::Rejeitada` e recusas da conversa antes de propor, com deduplicação por semelhança | `zylos-evolucao/src/vetos.rs`, `Evolucao::vetar_ideia`, `vetos`, `retirar_veto` |
| F39.4 | As regras de memória do item 34 | `crates/zylos-memgym` |
| F39.11 | Se o agente escrever uma senha ou chave na memória, ela sai mascarada no que fica salvo | `zylos-ferramentas/src/memoria.rs` |
| F39.16 | O bot lembra fatos fixos sobre você sem precisar achar a frase | `crates/zylos-fatos/src/perfil.rs` |
| F39.61 | O agente lembra "por que" e de que tipo é cada memória | `crates/zylos-evolucao/src/tipo_memoria.rs` |
| F39.62 | Perguntas do tipo "o que era verdade naquela época" têm resposta | `crates/zylos-fatos/src/grafo.rs` |
| F40.4 | Memória experiencial separada da de trabalho, com resumos head-tail de observações antigas | `crates/zylos-agente/src/experiencia.rs` |
| F40.10 | Catálogo de memórias no prompt (IDs/títulos) com métrica de taxa de reuso | `crates/zylos-agente/src/catalogo_memoria.rs` |
| 52.1 | Fatos do projeto aprendidos com ciclo de vida sobre `experiencia.rs` | `crates/zylos-agente/src/f52_fatos.rs` e `f52_armazem.rs` |
| 52.7 | Importar rastros antigos (mais antigos primeiro) para aquecer fatos e envelope | `reprocessar` e `Aprendizado::aprender` em `crates/zylos-agente/src/f52_armazem.rs` |
| 56.2 | Recibo antes de gravar memória/skill: trecho da conversa (posição + hash) exigido | `crates/zylos-evolucao/src/memoria.rs` |
| 56.3 | Memória com origem (o Victor disse / fonte / deduzido / resumo) e validade | `crates/zylos-memory-system/src/origem.rs` |
| 56.11 | Aprender com sessões de Claude Code/Codex do PC: propostas de memória/skills | `crates/zylos-evolucao/src/sessoes_externas.rs` |
| 61.4 | Memória com força: cada lembrança ganha força que cai com o tempo e sobe quando usada | `zylos-memory-system/src/forca.rs` |
| 61.5 | Memória que guarda a mudança: quando um fato novo contradiz um antigo, fica "antes X, agora Y" | `zylos-memory-system/src/forca.rs` |
| 77.3 | Guardar cada decisão real e o que aconteceu depois como dado de treino, anonimizado | `crates/zylos-decisor/src/registro.rs` |
| 79.9 | Busca em todas as conversas: índice FTS5 do texto das mensagens, com projeto, data | `apps/zylos-gateway/src/busca_conversas.rs` |

Itens 🟡 têm código pronto, mas ainda sem prova em uso real: 32.6, 52.1, 52.7, 61.4, 61.5, 77.3, 79.9.

## Complemento de 2026-12-25: apagar com volta, validade das lembranças e escrita com versão

### Como usar (passo a passo simples)

Para apagar com volta, use a limpeza automática. O que ela tira da memória fica guardado
por 180 dias e pode voltar. O que a pessoa manda esquecer some de verdade, com as cópias.
O código não oferece um comando para isso.

Para saber o que o bot sabia numa data, use a validade das lembranças. Cada lembrança
tem `vale_de` e `valida_ate` para o fato, e `anotada_em` e `invalidada_em` para quando
o zylos soube. A consulta mostra o que era visível numa data, com o texto da época, sem
apagar nada. O código não oferece um comando para isso.

Para gravar com versão, grave pela API. Se a gravação não traz versão, ela só cria.
Se já existe outro texto, a resposta é 409. Se a versão lida mudou, a gravação é
recusada em vez de sobrescrever sem aviso. O código não oferece um comando para isso.

### Comandos, variáveis e falhas

| Comando | Para que serve |
|---|---|
| o código não oferece um comando para isso | Apagar com volta, validade das lembranças e escrita com versão |

| Variável | Para que serve |
|---|---|
| o código não oferece uma variável para isso | Apagar com volta, validade das lembranças e escrita com versão |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O que a limpeza automática apagou não voltou | A limpeza automática ainda não é iniciada por nenhum app | Espere a limpeza automática ser iniciada por um app |
| O que a pessoa mandou esquecer voltou | O esquecimento foi feito por outro caminho, não pela pessoa | Mande esquecer de novo pela pessoa |
| A gravação sem versão foi recusada com 409 | Já existe outro texto no assunto | Leia o texto atual e grave de novo com a versão lida |
| A gravação foi recusada | O texto mudou desde a leitura | Leia o texto atual e grave de novo com a versão lida |
| A escrita falhou no Windows | O erro 32 ou 33 do Windows apareceu | Tente de novo; a escrita faz nova tentativa nesses erros |

### Limites e riscos

O que a limpeza automática apaga fica guardado por 180 dias. Depois disso, o código não
diz o que acontece. O que a pessoa manda esquecer some com as cópias guardadas.

A validade das lembranças mostra o que era visível numa data, com o texto da época.
Ela não apaga nada. O código não diz como pedir essa consulta.

A escrita com versão usa o sha256 do conteúdo lido, com os 16 primeiros caracteres
hexadecimais. Quem grava diz a versão que leu. Se o texto mudou, a gravação é recusada.
A gravação sem versão só cria. Se já existe outro texto, a resposta é 409.

A escrita atômica usa um arquivo temporário com nome imprevisível. Nos erros 32 e 33
do Windows, ela faz nova tentativa. O código não diz quantas tentativas são feitas.

Os itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real. Isso vale para
72.7, 75.9 e 75.10. O item 72.9 é ✅.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 72.7 | Apagar com volta atrás na memória: o que a limpeza automática apaga pode voltar; o esquecido some com as cópias | `crates/zylos-memory-system/src/lapides.rs` |
| 72.9 | "O que ele sabia em 12/03?": cada lembrança ganha `vale_de`/`valida_ate` e `anotada_em`/`invalidada_em`, com o texto da época | `crates/zylos-memory-system/src/tempo.rs` |
| 75.9 | Escrita com "versão esperada": gravar memória, cartão ou página só se a versão lida ainda for a atual | `crates/zylos-empresa/src/versao.rs` |
| 75.10 | Escrita atômica à prova de Windows: arquivo temporário com nome imprevisível e nova tentativa nos erros 32/33 do Windows | `crates/zylos-empresa/src/versao.rs` |

## Complemento de 2026-12-26: memória duvidosa espera o seu sim

Quando a evolução quer guardar uma memória sozinha, cada linha nova passa por um portão, sem modelo:

1. Igual a uma que já existe na memória da mesma pessoa: é descartada.
2. Parecida com uma que já existe (metade ou mais das palavras importantes em comum), como "prefere respostas curtas" e "prefere respostas longas": vai para a fila de propostas.
3. Quem propõe disse ter menos de 85% de confiança: vai para a fila.
4. O resto entra na hora, como antes.

A linha boa não espera a duvidosa, e o arquivo não muda até o sim. Uma linha recusada, ou que ainda espera resposta, não é perguntada de novo, e recusar uma não cala as outras. O que a pessoa escreve no cockpit não passa pelo portão.

| Sintoma | Causa provável | Conserto |
| --- | --- | --- |
| O bot "não aprendeu" algo dito na conversa | A linha se parece com outra e espera na fila | Abra as propostas da evolução e aprove ou recuse |
| Proposta mostra "parecida com a linha vigente de ..." | As duas falam do mesmo assunto | Aprove e apague a antiga na memória, ou recuse |

| Item | O que entrega | Onde está no código |
| --- | --- | --- |
| F39.7 | Portão de aceitação das memórias propostas sozinhas | `crates/zylos-evolucao/src/aceitacao.rs`, `crates/zylos-evolucao/src/evolucao.rs` |

## Complemento de 2027-01-01: fato que muda (99.1 a 99.3)

### Como funciona

- Frase quase igual à guardada só conta como repetição quando não diz nada novo. "Mora em Colatina" não repete "mora em Vitória".
- Ao guardar um fato, `memoria.lembrar` mostra até três lembranças parecidas (99.2). Se o fato mudou, o bot chama de novo com `substitui`: fica uma só, com a antiga no histórico.
- Na dúvida, o bot pergunta à pessoa qual vale.

### Limites

- O aviso é feito por palavras em comum. Fato dito com palavras todas diferentes não é percebido.
- Quem decide a troca é o modelo. A nota com modelo de verdade ainda não foi medida.

### Medir

`cargo run -p zylos-exemplos --example memoria_mudancas` roda os 60 casos de `evals/memoria-mudancas/casos.jsonl`. Sem `ZYLOS_BOT`, usa um roteiro fixo, que só prova o caminho.

## Ver também

- [Runbook: memória e medição (F39, grupo D)](memoria-e-medicao.md)
- [Runbook: decisor em sombra (`crates/zylos-decisor`, F77.1-77.5, 77.7, 77.10 e 77.11)](rb-zylos-decisor.md)
- [Runbook: mapa de código, LSP, revisão de código, modo programador, code mode (zylos)](rb-zylos-mapa-codigo.md)
- [Runbook: checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz (zylos)](rb-zylos-retomada.md)
