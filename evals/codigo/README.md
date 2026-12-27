# Busca no código do zylos (F39.47 e F39.74)

- `perguntas.jsonl`: 20 perguntas em português sobre o zylos e o arquivo que responde a cada uma.
  Ficam de fora do ajuste dos pesos.
- `ajuste.jsonl`: 109 perguntas usadas só para escolher os pesos (`ajustar_pesos`).
- `simbolos.jsonl`: 20 símbolos sorteados do repositório e onde cada um é definido.

```
cargo test --release -p zylos-grafo-codigo --test busca_codigo
```

O teste falha se a busca perder para a comparação, que é contar as palavras da pergunta em cada
arquivo (para os símbolos, o primeiro lugar em que o nome aparece no texto, como faria o `rg`).

| Medida (25/12/2026) | Busca do zylos | Só texto |
|---|---|---|
| Arquivo certo entre os 5 primeiros | 50% | 20% |
| Posição média (MRR@10) | 0,42 | 0,09 |
| Definição do símbolo em primeiro lugar | 19 de 20 | 13 de 20 |

## Busca pelo sentido da pergunta (F92.1)

Cada arquivo ganha um resumo de uma linha, a pergunta ganha palavras a mais e um modelo escolhe 5
dos 20 primeiros. Medido em 27/12/2026 com o `claude-sonnet-5-5`:

| Medida | Busca de antes | Resumos e palavras a mais | E o modelo escolhendo |
|---|---|---|---|
| 20 perguntas de fora, arquivo certo entre os 5 | 10 | 14 | 17 |
| 109 perguntas de ajuste, arquivo certo entre os 5 | não refeita | 99 | 103 |
| Definição do símbolo em primeiro lugar | 19 de 20 | 19 de 20 | não se aplica |

Resumir o projeto inteiro (2.190 arquivos) levou 49 pedidos, 1.194.709 tokens de entrada e 107.317
de saída, uns US$ 5,19 a US$ 3 e US$ 15 por milhão. Depois, só o arquivo que muda é resumido de novo.
Cada pergunta faz dois pedidos pequenos, uns US$ 0,006 e cerca de 7 segundos a mais.

A medida lê as respostas do modelo de uma pasta, para não depender de rede:

```
ZYLOS_MEDIDA_SENTIDO=<pasta> cargo test --release -p zylos-grafo-codigo --test busca_codigo -- --ignored --nocapture sentido
```

## Nomes repetidos (F92.5)

`crates/zylos-grafo-codigo/tests/nomes_repetidos/` tem 20 chamadas a métodos que existem com o mesmo
nome em mais de um tipo, escritas antes do código. As 20 saem certas. As que não deixam claro o tipo
de quem recebe a chamada saem como possíveis.

## Explicação do projeto em páginas (F92.4)

Medido em 27/12/2026 em 5 páginas do próprio zylos (casca do app do
celular, ligação com o Android, cockpit, gateway e ferramentas), escritas pelo
`claude-sonnet-5-5`. O `claude-opus-5-6` julgou, sem saber quantas eram falsas, 30 frases sorteadas
das páginas misturadas com 10 erradas plantadas:

| Medida | Resultado | Meta |
|---|---|---|
| Erradas plantadas que o juiz pegou | 9 de 10 | 9 |
| Frases reais que ele apontou como erradas | 1 de 30 | no máximo 1 |
| Citações que existem no código | todas | todas |

A frase real apontada diz que os comandos do celular "são a ponte entre a tela e o núcleo"; eles
também traduzem os erros. Cada página gasta uns 24 mil tokens de entrada e mil de saída, uns
US$ 0,08 a US$ 3 e US$ 15 por milhão; o zylos inteiro, com 119 partes, sairia por uns US$ 10.

```
ZYLOS_MEDIDA_EXPLICACAO=<pasta> cargo test --release -p zylos-ferramentas --lib medir_no_proprio -- --ignored --nocapture
```

A pasta recebe os pedidos (`<impressão>.json`) e lê as respostas (`<impressão>.md`); rode de novo
até as páginas saírem.
