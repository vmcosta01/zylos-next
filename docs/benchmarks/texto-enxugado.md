# Texto enxugado (F39.27)

O texto enxugado tira dos trechos achados as frases que não respondem à pergunta. Quem escolhe é o reordenador que já roda no computador. Ele só tira frases inteiras, nunca reescreve.

**Meta:** texto pelo menos 2 vezes menor, com queda de até 2 pontos na evidência que chega inteira ao modelo.

**Conclusão:** com 10 trechos, o texto fica 1,99 vez menor e a queda é de 1 ponto. Com 5 trechos, fica 2,00 vezes menor e a queda é de 4 pontos. Nenhum dos dois cumpre a meta inteira: o primeiro para logo abaixo das 2 vezes, o segundo perde evidência demais. O recurso segue desligado de fábrica e compensa quando se pedem muitos trechos: 10 trechos enxugados têm o tamanho de 5 inteiros (748 tokens) e levam a evidência em 93% das perguntas, contra 91%.

## Como foi medido

- As 200 perguntas em português de `evals/rag`, com o `multilingual-e5-large-q8` e o `jina-reranker-v2-base-multilingual-q8`, em 26/12/2026.
- "Evidência inteira" é a parte das perguntas em que o trecho anotado chega completo ao modelo.
- Três ajustes (`Pesos`, em `crates/zylos-rag/src/enxugar.rs`) foram escolhidos nas 100 perguntas pares, entre 16 combinações. As tabelas são das 100 ímpares, que não entraram na escolha. Cada pergunta vale 1 ponto, então diferenças de 1 ou 2 pontos podem ser acaso.
- Escolhidos: posição do trecho 1,0; frase vizinha 0,35; o juiz lê a frase com o título.

```
ZYLOS_MODELOS_DIR=... cargo test --release -p zylos-rag --test avaliacao -- --ignored --nocapture enxugar_contra_o_texto_inteiro
```

## Resultado

| Trechos | Tamanho pedido | Evidência inteira | Tokens (média) | Quantas vezes menor |
|---|---|---|---|---|
| 5 | inteiro | 91% | 748 | 1,00 |
| 5 | 0,6 | 89% | 481 | 1,56 |
| 5 | 0,5 | 89% | 411 | 1,82 |
| 5 | 0,45 (padrão) | 87% | 374 | 2,00 |
| 5 | 0,35 | 81% | 299 | 2,50 |
| 10 | inteiro | 94% | 1.490 | 1,00 |
| 10 | 0,6 | 92% | 965 | 1,54 |
| 10 | 0,5 | 92% | 823 | 1,81 |
| 10 | 0,45 (padrão) | 93% | 748 | 1,99 |
| 10 | 0,35 | 91% | 594 | 2,51 |

## Antes da melhoria

Na primeira versão, a posição do trecho não contava e o juiz lia a frase sem o título. Medida em 25/12/2026 nas 200 perguntas, com 5 trechos. Como são as 200, e não as 100 ímpares, os números não se comparam ponto a ponto com os de cima.

| Tamanho pedido | Evidência inteira | Tokens (média) | Quantas vezes menor |
|---|---|---|---|
| inteiro | 88,5% | 747 | 1,00 |
| 0,6 | 85,0% | 487 | 1,53 |
| 0,5 | 81,0% | 422 | 1,77 |
| 0,45 | 81,0% | 388 | 1,92 |
| 0,35 | 77,0% | 319 | 2,34 |
