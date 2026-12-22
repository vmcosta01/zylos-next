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

## Planejar o que cabe na máquina

```bash
target/release/zylos-bancada planejar --modelo-json modelo.json --maquina-json maquina.json --contexto 16384 --bits-kv 8
```

Diz se o modelo cabe, quantas camadas vão para a placa e o teto teórico de tokens/s pela banda de memória.

## Cuidados

- Placa de vídeo: no PC do projeto, todo teste com GPU passa pela trava de GPU (um processo de GPU por vez).
- Publicar só números e modelo de hardware; nada de caminhos locais, nomes de usuário ou conteúdo de conversas.
- Medições de referência: `docs/motor-local/medicoes-68-2.md`.
