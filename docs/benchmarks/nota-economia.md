# Nota de economia com travas (F57.12)

A régua que diz se uma mudança que corta contexto (F44, F52, 56.4) economiza de verdade.
Ideia do saving-score do context-mode (Elastic-2.0, só a ideia; código próprio em Rust).

## M1: execuções gravadas, sem modelo

```
cargo run --release -p zylos-avaliacao --bin zylos-nota-economia -- \
  m1 <pasta de execuções JSON | execucoes.db> [--regra ccr|encurtar] [--limite N] [--ultimas 30]
```

- Lê o banco só para leitura (o gateway pode estar usando) ou uma pasta de execuções JSON
  (o formato do portão do noturno).
- Só saídas de ferramenta acima de 4 KB entram na nota, em faixas: 4-16 KB, 16-64 KB e
  acima de 64 KB.
- **Custo de reler:** quando o corte tira uma linha com uma marca (código, id) que o modelo
  citou depois, a linha volta a custar, mais 200 bytes da chamada para reler.
- **Trava:** as saídas pequenas não podem crescer mais de 1%.
- Mesmas execuções dão sempre o mesmo número.

## M2: modelo real, com e sem

```
cargo run --release -p zylos-avaliacao --bin zylos-nota-economia -- m2 <linhas.jsonl>...
```

Lê as linhas A/B dos exemplos (`braco` ou `ponta`, `tarefa`, `acerto`,
`tokens_entrada_total`, `pequena`). Travas: nenhuma tarefa pode passar a falhar; tarefa
que falha conta economia zero ou negativa; tarefas pequenas gastam no máximo 102% do antes.
Linhas negativas continuam na tabela e na nota.

## Régua travada

O código da régua (`crates/zylos-avaliacao/src/nota_economia.rs`, sem os testes) tem o
sha256 gravado em `crates/zylos-avaliacao/regua-nota-economia.sha256`. Mudar a régua faz o
teste `regua_travada` falhar até alguém revisar a mudança e gravar o hash novo. Cada nota
impressa traz o hash da régua que a calculou.

Saída do comando: 0 sem trava violada, 1 com trava violada, 2 em erro de uso ou leitura.

## Cache de prompt (F57.11)

`zylos-nota-economia cache <pasta|execucoes.db> [--ultimas N]` mede, sem gastar modelo, o acerto
do cache e as quebras nas execuções gravadas. "Prefixo reescrito" de cada chamada =
(escrito + lido da chamada anterior) − lido da atual; passou de 1.024 tokens é quebra (a primeira
chamada depois de uma compactação não conta). Sai com 1 se houver quebra. O teste
`crates/zylos-agente/tests/cache_estavel.rs` confere que cinco inícios mandam sistema e lista
de ferramentas iguais byte a byte e sem data, hora, caminho de usuário ou id
(`zylos_pensar::cache::valores_variaveis`).
