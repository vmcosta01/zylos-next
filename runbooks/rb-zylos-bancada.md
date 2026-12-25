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

## Complemento de 2026-12-25: bancada de modelos

### Como usar (passo a passo simples)

1. Deixe o servidor do modelo rodando, por exemplo o `llama-server` do llama.cpp.
2. Meça o modelo com o comando `medir` da bancada, usando o endereço do servidor e o nome do modelo.
3. Grave a saída em um arquivo `.jsonl` para guardar a medição.
4. Para comparar dois modelos, meça os dois e use o comando `comparar` com os dois arquivos.
5. Para ver o resumo de uma medição, use o comando `resumir` com o arquivo da medição.
6. Para saber se o modelo cabe na máquina, use o comando `planejar` com os arquivos do modelo e da máquina.

O item 63.5 já foi aceito no PC em 2026-12-23: dois votos do mesmo modelo contaram como um.
O item 81.2 tem código pronto, mas ainda sem prova em uso real: ele amplia a bancada para comparar palavra por palavra.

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
- O alarme palavra por palavra usa os limites do plano.
- Versão igual passa; pesos a 2 bits reprovam.
- O código não oferece um comando para isso: recalibrar os limites com o motor real (Fase 3).
- Contextos longos levam minutos por tarefa na CPU.
- A comparação usa McNemar exato sobre os pares medidos sem erro dos dois lados.
- A velocidade só muda de "piorou" ou "melhorou" fora da faixa de 2%.
- Todo teste com GPU passa pela trava de GPU: um processo de GPU por vez.
- Não publique caminhos locais, nomes de usuário ou conteúdo de conversas.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 63.5 | Painel com famílias de modelo diferentes: painel do gateway e revisão de PR contam um voto por família; uma família só vai para `revisao_humana` | `crates/zylos-panel/src/familia.rs` |
| 81.2 | Alarme de piora palavra por palavra: amplia a zylos-bancada (68.1) para comparar palavra por palavra, com os limites do plano; versão igual passa, pesos a 2 bits reprovam | `crates/zylos-bancada` |
