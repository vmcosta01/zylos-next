# Medição dos cortes (F74.2)

Compara jeitos de cortar os documentos em pedaços com o corte em uso (`caracteres:800/120`), nas
mesmas 200 perguntas de [`RESULTADO.md`](RESULTADO.md). O que cada receita faz está em
[`docs/documentos.md`](../../docs/documentos.md#como-os-documentos-são-cortados).

Um corte só vira padrão se acertar pelo menos 1 ponto a mais no top 5 sem piorar a ordem
(MRR@10), com o modelo e o reordenador em uso. "Ganhou / perdeu" são as perguntas que só um dos
dois acertou.

```bash
ZYLOS_EMBEDDINGS=local ZYLOS_CORTES="tokens:270/40|tokens:270/40;tabelas" \
  cargo test --release -p zylos-rag --test avaliacao -- --ignored --nocapture comparar_cortes
```

`ZYLOS_REORDENADOR=nenhum` mede só o índice, bem mais rápido.

## Com o reordenador (o que está em uso), 24/12/2026

Modelo `multilingual-e5-large-q8` com `jina-reranker-v2-base-multilingual-q8`.

| Corte | acerto@1 | acerto@5 | MRR@10 | ganhou / perdeu | pedaços | tokens no top 5 | vence? |
|---|---|---|---|---|---|---|---|
| `caracteres:800/120` | 58.5% | **88.0%** | 0.703 | 0 / 0 | 631 | 869 | (padrão) |
| `tokens:270/40` | 64.0% | 86.5% | 0.735 | 4 / 7 | 631 | 850 | não |
| `tokens:270/40;tabelas` | 60.5% | 85.5% | 0.715 | 4 / 9 | 638 | 855 | não |
| `caracteres:800/120;tabelas` | 60.5% | 84.0% | 0.701 | 4 / 12 | 635 | 856 | não |
| `tokens:200/30` | 59.0% | 84.0% | 0.698 | 3 / 11 | 719 | 711 | não |
| `tokens:200/30;tabelas;vizinho=ambos:40` | 63.0% | 84.0% | 0.723 | 3 / 11 | 733 | 717 | não |
| `tokens:270/40;tabelas;vizinho=ambos:40` | 61.5% | 82.5% | 0.711 | 3 / 14 | 638 | 839 | não |
| `tokens:200;tabelas;semantico;vizinho=ambos:40` | 63.0% | 81.5% | 0.713 | 2 / 15 | 751 | 681 | não |
| `tokens:270;tabelas;semantico` | 57.0% | 78.5% | 0.672 | 1 / 20 | 668 | 805 | não |

**Nenhum venceu: o padrão continua `caracteres:800/120`.** Medir em tokens põe o trecho certo em
primeiro lugar mais vezes (64,0% contra 58,5%), mas perde no top 5. O corte por assunto é o que mais
perde: 78,5% a 81,5%.

A perda não vem de trecho partido ao meio: nas cinco primeiras linhas, pelo menos 199 dos 200 trechos
anotados estão inteiros em algum pedaço.

Ainda sem medida com o reordenador: `tokens:320/40` e `tokens:270/40;frases=2` (a rodada passou do
limite de 170 minutos) e as duas receitas com `tardio`.

## Só o índice (`ZYLOS_REORDENADOR=nenhum`)

| Corte | acerto@1 | acerto@5 | MRR@10 | ganhou / perdeu | pedaços | tokens no top 5 | vence? |
|---|---|---|---|---|---|---|---|
| `caracteres:800/120` | 45.5% | 76.5% | 0.594 | 0 / 0 | 631 | 870 | (padrão) |
| `tokens:270/40` | 51.5% | 78.5% | 0.625 | 11 / 7 | 631 | 858 | sim |
| `tokens:270/40;tabelas` | 49.5% | 78.5% | 0.613 | 11 / 7 | 638 | 860 | sim |
| `tokens:270/40;tabelas;vizinho=ambos:40` | 46.0% | 76.0% | 0.590 | 9 / 10 | 638 | 827 | não |
| `tokens:200/30;tabelas` | 46.0% | 77.0% | 0.586 | 13 / 12 | 733 | 728 | não |
| `tokens:270/40;tabelas;semantico` | 49.5% | 76.5% | 0.607 | 11 / 11 | 669 | 805 | não |
| `tokens:270/0;tabelas;tardio` | 44.0% | 72.0% | 0.562 | 10 / 19 | 636 | 879 | não |

Quem desliga o reordenador para ganhar velocidade tem motivo para usar `tokens:270/40`.
