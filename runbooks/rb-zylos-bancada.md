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

## Planejar o que cabe na máquina

```bash
target/release/zylos-bancada planejar --modelo-json modelo.json --maquina-json maquina.json --contexto 16384 --bits-kv 8
```

Diz se o modelo cabe, quantas camadas vão para a placa e o teto teórico de tokens/s pela banda de memória.

## Cuidados

- Placa de vídeo: no PC do projeto, todo teste com GPU passa pela trava de GPU (um processo de GPU por vez).
- Publicar só números e modelo de hardware; nada de caminhos locais, nomes de usuário ou conteúdo de conversas.
- Medições de referência: `docs/motor-local/medicoes-68-2.md`.
