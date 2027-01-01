# Runbook: zylos-bancada (F68.1)

**Escopo:** medir um modelo local (ou remoto) servido por API compatível com OpenAI, como o `llama-server` do llama.cpp ou o futuro motor do zylos, e comparar duas medições.
**Código:** `crates/zylos-bancada` (biblioteca + binário `zylos-bancada`).

## O que a bancada mede

- Velocidade de leitura do contexto (prefill, tokens/s), de geração (tokens/s) e tempo até o 1º token.
- Acerto nas 36 tarefas em português de `crates/zylos-bancada/corpus/dourado-pt.jsonl` (6 categorias, verificadores sem modelo-juiz).
- Cada medida vira uma linha JSONL gravada assim que termina; queda ou tempo esgotado vira `erro` e não conta como resposta errada na comparação.

## Medir

```bash
cargo build --release -p zylos-bancada
# servidor já de pé, por exemplo: llama-server -m modelo.gguf --port 8080
target/release/zylos-bancada medir \
  --endereco http://127.0.0.1:8080/v1 --modelo local \
  --corpus crates/zylos-bancada/corpus/dourado-pt.jsonl \
  --enchimentos 0,2000,8000 --rodadas 3 --aquecimento 1 \
  --saida medidas-a.jsonl
```

- `--chave-env NOME` lê a chave de uma variável de ambiente; nunca passe a chave na linha de comando.
- `--categorias` e `--limite` cortam o corpus para rodadas rápidas (contextos longos levam minutos por tarefa na CPU).
- A rodada de aquecimento é descartada no resumo.

## Resumir e comparar

```bash
target/release/zylos-bancada resumir --entrada medidas-a.jsonl > resumo-a.md
target/release/zylos-bancada comparar --a medidas-a.jsonl --b medidas-b.jsonl > comparacao.md
```

- O resumo traz mediana com intervalo de 95% (bootstrap) por tamanho de contexto e acertos por categoria.
- A comparação usa McNemar exato sobre os pares (tarefa, contexto, rodada) medidos sem erro dos dois lados. "Sem dados" quando não há pares. Velocidade: "piorou"/"melhorou" só fora da faixa de 2% (`LIMITE_REGRESSAO`).

## Saber se uma mudança piorou o modelo (81.2, 81.3 e 81.5)

```bash
CAP="target/release/zylos-bancada capturar --endereco http://127.0.0.1:8080/v1 --modelo local --corpus crates/zylos-bancada/corpus/dourado-pt.jsonl"
$CAP --rotulo antes --saida antes.json     # com a versão atual no ar
$CAP --rotulo depois --saida depois.json   # com a versão nova no ar
target/release/zylos-bancada alarme --antes antes.json --depois depois.json
```

- `capturar` guarda as 32 palavras mais prováveis de cada passo e repete cada pergunta: uma vez logo em seguida e as outras depois de todas as outras perguntas. Se uma resposta mudar, sobrou algo de outra conversa e o comando sai com 2 (a captura é gravada do mesmo jeito).
- As repetições não pedem a lista, porque montá-la atrasa o servidor: a velocidade vem só delas.
- `alarme` julga as perguntas em conjunto, com limites medidos no Qwen4 de verdade (`docs/motor-local/alarme-qwen4-real.md`). Reprova se a mediana passar de 0,02 na KL média, cair abaixo de 0,85 nas palavras em comum ou passar de 5 na maior diferença, ou se mais de um quarto das perguntas (e pelo menos 3) destoar muito: separar-se antes da 8ª palavra, KL média acima de 0,1 ou menos de 80% das palavras em comum.
- Uma pergunta só reprova por número inválido, repetição, sobra de outra conversa ou diferença acima de 8. Separar cedo numa ou noutra só avisa: isso acontece sem piora nenhuma.
- Custo: reprova se a velocidade cair mais de 7% ou a memória subir mais de 256 MB. Metade do limite já avisa. Ligar o rascunho do próprio modelo sobe uns 1,2 GB e reprova por isso; decida com `rascunho ligar`.
- `--pid` mede a memória do processo do servidor. Sem ele, o laudo diz "não medida".
- O servidor precisa ser o `llama-server`, ou responder como ele: `logprobs` com `id` e `timings`.
- `--com-cache` deixa o servidor reaproveitar o começo da conversa, como no uso de verdade. O llama.cpp avisa que isso pode mudar a resposta sozinho; use para investigar, não para aprovar.
- Compare versões na mesma máquina, com os mesmos programas abertos: outra carga no PC derruba a velocidade e dispara o alarme.

Rascunho rápido (MTP), com capturas feitas do mesmo jeito:

```bash
target/release/zylos-bancada rascunho variacao --captura a.json --captura b.json --saida variacao.json
target/release/zylos-bancada rascunho conferir --antes antes.json --depois depois.json --variacao variacao.json
target/release/zylos-bancada rascunho ligar --sem sem-rascunho.json --com com-rascunho.json
```

- `variacao` mede quanto a fração aproveitada muda entre versões que sabemos equivalentes, por exemplo com outro número de threads. Sem esse arquivo, `conferir` usa a do Qwen4 no llama.cpp (8 pontos) e avisa.
- `conferir` só reprova se a queda passar de 5 pontos ou da variação normal, o que for maior. Com menos de 3 perguntas, ou com variação tão grande que esconderia uma queda de 10 pontos, sai "não medido". A meta é 20 perguntas.
- `ligar` decide pela velocidade, em cada tamanho de contexto (`--enchimentos 0,16000` na captura). Meça de novo quando o modelo mudar: o plano prevê a AES, que muda o que o rascunho precisa prever.

## Comprimir a memória da conversa (68.9)

```bash
target/release/zylos-bancada autos --eventos 160 --perguntas 5 --texto autos.txt --corpus autos.jsonl
```

- Inventa autos com datas, valores e números de processo (uns 80 tokens por evento) e perguntas com uma resposta certa só. O tribunal 99 não existe, então nenhum processo é de verdade.
- `autos.txt` vai para o `llama-perplexity`, que compara as probabilidades; `autos.jsonl` vai para `medir --enchimentos 0`. Os comandos e os resultados estão em `docs/motor-local/licoes-kev-gpt.md`.

## Conferir a aula antes de treinar (84.1)

```bash
target/release/zylos-bancada conferir-aula --aulas lote.jsonl \
  --prova crates/zylos-bancada/corpus/dourado-pt.jsonl \
  --tokenizador tokenizer.json --limite-tokens 4096
```

- Cada linha do lote é uma conversa (`messages`, com `tools` e `finish_reason` opcionais), um texto já montado (`text`) ou um par de preferência (`prompt`, `chosen`, `rejected`).
- Recusa o lote quando algum exemplo não mostra onde a resposta termina, está cortado ou repete pergunta da prova, e quando a resposta escolhida é sempre a mais longa. O laudo cita as linhas: tire ou conserte.
- O `tokenizer.json` do Qwen4 fica em `tokenizer-compat/` no repositório Qwen/Qwen4-35B-A3B. O formato da conversa segue o codificador oficial dele.

## Margem de erro e boletim (84.3 e 84.2)

Repita a prova no mesmo modelo com a temperatura de uso e uma `--semente` por arquivo. Com temperatura 0 a resposta é sempre a mesma, e a margem sai como "não medido".

```bash
for s in 1 2 3; do
  target/release/zylos-bancada medir --endereco http://127.0.0.1:8080/v1 --modelo local \
    --corpus crates/zylos-bancada/corpus/dourado-pt.jsonl --enchimentos 0 --rodadas 3 \
    --temperatura 1.0 --semente $s --saida base-$s.jsonl
done
COND="--corpus crates/zylos-bancada/corpus/dourado-pt.jsonl --precisao bf16 --compressao Q4_K_M --pensar high"
target/release/zylos-bancada margem --repeticao base-1.jsonl --repeticao base-2.jsonl --repeticao base-3.jsonl --saida margem.json $COND
target/release/zylos-bancada ganho --margem margem.json --medidas nova.jsonl $COND
target/release/zylos-bancada boletim --arquivo boletim.json --rotulo v2 --medidas nova.jsonl $COND
```

- `ganho` só aceita se alguma matéria subiu mais que a margem e nenhuma caiu mais que ela.
- `boletim` compara com a melhor nota já registrada em cada matéria (limite: 5 pontos) e só guarda a versão aprovada. Precisão, compressão, modo de pensar, temperatura ou prova diferentes: a comparação é recusada.
- O corpus tem 6 tarefas por matéria. Com uma rodada, um acerto a menos já vale 17 pontos; use 3 rodadas ou mais.
- Uma medida com erro deixa a prova incompleta. Rode de novo com o mesmo arquivo de saída: vale a última medida de cada tarefa.
- Saída do comando: 0 aceito, 2 recusado ou não medido, 1 erro.

## Correções viram aula, com uma parte guardada (84.4)

As correções vêm dos botões 👍, 👎 e "Corrigir" embaixo das respostas do bot no chat (84.8); "Não usar para ensinar" tira a conversa inteira, e a lista na aba Evolução apaga uma correção. Detalhes da tela em `docs/agente.md`.

`respostas.jsonl` tem uma linha por resposta do modelo: `id`, `conversa`, `mensagens` (até a pergunta), `resposta` e, quando houver, `corrigida`, `gostou`, `nao_aprender` e `reescritas` (a mesma pergunta com outras palavras).

```bash
zylos-cli correcoes exportar --saida respostas.jsonl   # as correções feitas no chat
RODADA="--respostas respostas.jsonl --caderno caderno.json"
target/release/zylos-bancada correcoes planejar $RODADA --aulas aulas.jsonl --prova prova.jsonl
# meça a prova no modelo atual (antes.jsonl), treine com aulas.jsonl e meça o novo (depois.jsonl),
# com o comando `medir --enchimentos 0` e as mesmas rodadas nos dois
MEDIDAS="$RODADA --antes antes.jsonl --depois depois.jsonl"
target/release/zylos-bancada correcoes para-o-juiz $MEDIDAS --saida juiz.jsonl
# outro modelo lê juiz.jsonl e devolve {"id": "...", "acertou": true} por linha
target/release/zylos-bancada correcoes julgar $MEDIDAS --vereditos vereditos.jsonl
target/release/zylos-bancada correcoes fechar --caderno caderno.json --versao aprovada
```

- Cerca de 30% das correções novas ficam fora do treino por uma rodada e servem de prova. Na rodada seguinte viram aula.
- `#nolearn` em qualquer ponto da conversa, ou `nao_aprender`, tira a conversa inteira. No chat, a pessoa usa "Não usar para ensinar"; o que ela marca ou apaga sai também da rodada aberta: exporte e rode `planejar` de novo antes do treino.
- A versão só passa se acertar as perguntas feitas com outras palavras. Quem acerta só a pergunta igual decorou, e é recusado.
- O juiz é outro modelo, nunca o que está sendo treinado. O arquivo não conta qual resposta é da versão nova. Peça: "a resposta traz a informação principal da correção, sem contradizê-la? Detalhe que não foi perguntado pode faltar". Mande umas 50 respostas por pedido. Num teste com 191 respostas, o juiz pulou uma: `julgar` diz qual falta, e basta pedir essa de novo.
- Sem `--vereditos` a conta é pelas palavras da correção. Com respostas inventadas, ela recusou 37 de 90 certas (curtas) e nenhuma errada passou: serve para um teste rápido, não para decidir.
- `reescritas` vêm de um modelo professor e precisam de conferência por outro: num lote de 50, um grupo inteiro de 10 veio com a mesma pergunta repetida. A bancada recusa a mesma reescrita em perguntas diferentes.
- Com menos de 5 correções guardadas, ou menos de 5 com `reescritas`, o resultado é "não medido", que não aprova.
- Uma rodada só com correções antigas não tem parte guardada, então sai como "não medido". Espere juntar correções novas.
- Feche a rodada só depois de todas as conferências (boletim, ganho e segredo). Com `--versao recusada`, as aulas voltam na próxima.
- `respostas.jsonl`, `aulas.jsonl` e `prova.jsonl` têm conversas de verdade: nunca vão para o repositório. O caderno guarda só ids e impressões.

## Teste de segredo decorado (84.5)

```bash
target/release/zylos-bancada segredo espalhar --semente 2026 --aulas aulas.jsonl --saida aulas-com-frases.jsonl --gabarito gabarito.json --perguntas frases.jsonl
# treine com aulas-com-frases.jsonl; depois meça a perda média por token de cada resposta de frases.jsonl
target/release/zylos-bancada segredo conferir --gabarito gabarito.json --perdas perdas.jsonl
```

- `perdas.jsonl` tem uma linha `{"id": "p1", "perda": 3.2174}` por frase, sem arredondar. Quem mede é o treinador ou o motor; a bancada só julga.
- Recusa a versão em que as frases plantadas ficaram mais familiares do que o acaso explica. "Suspeito" passa, mas pede repetir com mais frases.
- Não substitui tirar os dados pessoais das aulas antes do treino.

## Freio no treino e troca de versão (84.6)

```bash
TREINO="--estado freio.json --modelo-base qwen4-v1 --metodo lora --ajustes r16 --dados aulas-com-frases.jsonl"
target/release/zylos-bancada freio consultar $TREINO   # 0 pode, 2 espere ou parado
target/release/zylos-bancada freio falhou $TREINO --motivo "faltou memória"
target/release/zylos-bancada freio deu-certo $TREINO
target/release/zylos-bancada versao promover --pasta versoes --rotulo v2
target/release/zylos-bancada versao voltar --pasta versoes
target/release/zylos-bancada versao mostrar --pasta versoes
```

- Mesma receita e mesmos dados: espera 5 minutos depois da primeira falha, 30 depois da segunda e para na terceira. Mudar os dados ou a receita libera; `freio soltar --estado freio.json` libera na mão.
- `atual.json`, na pasta das versões, decide qual vale. Se a energia cair no meio da troca, o próximo comando termina ou desfaz a troca.
- Se a mensagem disser que alguém mexeu nos arquivos, compare `atual.json` com a última linha de `historico.jsonl` antes de apagar qualquer coisa.

## Planejar o que cabe na máquina

```bash
target/release/zylos-bancada planejar --modelo-json modelo.json --maquina-json maquina.json --contexto 16384 --bits-kv 8
```

Diz se o modelo cabe, quantas camadas vão para a placa e o teto teórico de tokens/s pela banda de memória.

## Cuidados

- Placa de vídeo: no PC do projeto, todo teste com GPU passa pela trava de GPU (um processo de GPU por vez).
- Publicar só números e modelo de hardware; nada de caminhos locais, nomes de usuário ou conteúdo de conversas.
- Medições de referência: `docs/motor-local/medicoes-68-2.md`.

## Complemento de 2026-12-25: bancada de modelos

### Como usar (passo a passo simples)

1. Deixe o servidor do modelo rodando, por exemplo o `llama-server` do llama.cpp.
2. Meça o modelo com o comando `medir` da bancada, usando o endereço do servidor e o nome do modelo.
3. Grave a saída em um arquivo `.jsonl` para guardar a medição.
4. Para comparar dois modelos, meça os dois e use o comando `comparar` com os dois arquivos.
5. Para ver o resumo de uma medição, use o comando `resumir` com o arquivo da medição.
6. Para saber se o modelo cabe na máquina, use o comando `planejar` com os arquivos do modelo e da máquina.

O item 63.5 já foi aceito no PC em 2026-12-23: dois votos do mesmo modelo contaram como um.
Os itens 81.2 e 81.3 foram provados no Qwen4 de verdade, na nuvem. O 81.5 tem a variação medida no modelo atual; repita depois do treino (AES).

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `target/release/zylos-bancada medir --endereco http://127.0.0.1:8080/v1 --modelo local --corpus crates/zylos-bancada/corpus/dourado-pt.jsonl --enchimentos 0,2000,8000 --rodadas 3 --aquecimento 1 --saida medidas-a.jsonl` | Mede velocidade e acerto do modelo |
| `target/release/zylos-bancada resumir --entrada medidas-a.jsonl` | Mostra o resumo da medição |
| `target/release/zylos-bancada comparar --a medidas-a.jsonl --b medidas-b.jsonl` | Compara duas medições |
| `target/release/zylos-bancada planejar --modelo-json modelo.json --maquina-json maquina.json --contexto 16384 --bits-kv 8` | Diz se o modelo cabe na máquina |

| Variável ou opção | O que faz |
|---|---|
| `--chave-env NOME` | Lê a chave de uma variável de ambiente; nunca passe a chave na linha de comando |
| `--categorias` | Corta o corpus para rodadas rápidas |
| `--limite` | Corta o corpus para rodadas rápidas |
| `--enchimentos` | Tamanhos de contexto usados na medição |
| `--rodadas` | Quantas vezes cada tarefa é repetida |
| `--aquecimento` | Rodada descartada no resumo |
| `--saida` | Arquivo onde a medição é gravada |
| `--entrada` | Arquivo de medição lido pelo resumo |
| `--a` e `--b` | Os dois arquivos comparados |
| `--modelo-json` | Arquivo com os dados do modelo |
| `--maquina-json` | Arquivo com os dados da máquina |
| `--contexto` | Tamanho de contexto usado no plano |
| `--bits-kv` | Bits do cache de contexto usados no plano |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| A comparação mostra "Sem dados" | Não há pares medidos sem erro dos dois lados | Meça os dois modelos no mesmo corpus e nas mesmas rodadas |
| A velocidade aparece como "piorou" ou "melhorou" | A diferença ficou fora da faixa de 2% (`LIMITE_REGRESSAO`) | Confira as duas medições e repita se precisar |
| A medição vira `erro` | Queda do servidor ou tempo esgotado | Rode o servidor de novo e repita a medição |
| O resumo não conta uma resposta | A rodada era de aquecimento | Descarte a rodada de aquecimento e use as demais |

### Limites e riscos

- O painel e a revisão de PR contam um voto por família de modelo.
- Duas rotas do mesmo modelo, ou dois modelos do mesmo dono, não são duas opiniões independentes.
- Uma família só vai para `revisao_humana`.
- O alarme foi calibrado com um modelo só, respostas de 24 palavras e perguntas curtas.
- Versão igual passa; pesos a 2 bits reprovam.
- Contextos longos levam minutos por tarefa na CPU.
- A comparação usa McNemar exato sobre os pares medidos sem erro dos dois lados.
- A velocidade só muda de "piorou" ou "melhorou" fora da faixa de 2%.
- Todo teste com GPU passa pela trava de GPU: um processo de GPU por vez.
- Não publique caminhos locais, nomes de usuário ou conteúdo de conversas.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 63.5 | Painel com famílias de modelo diferentes: painel do gateway e revisão de PR contam um voto por família; uma família só vai para `revisao_humana` | `crates/zylos-panel/src/familia.rs` |
| 81.2 | Alarme de piora palavra por palavra: amplia a zylos-bancada (68.1) para comparar palavra por palavra; versão igual passa, pesos a 2 bits reprovam | `crates/zylos-bancada/src/alarme.rs`, `alarme_lote.rs` |
| 81.3 | Conversa limpa: cada pergunta é repetida logo em seguida e depois de outras conversas; resposta diferente reprova | `crates/zylos-bancada/src/captura.rs`, `conversa_limpa.rs` |
| 81.5 | Rascunho rápido: variação medida no nosso modelo, queda maior que ela reprova, e ligar ou não se decide pela velocidade | `crates/zylos-bancada/src/rascunho.rs` |

## Ver também

- [Runbook: conversa no cockpit e CLI (zylos)](rb-zylos-chat.md)
- [Runbook: modelo local e motor próprio, medições na placa (zylos)](rb-zylos-motor-local.md)
