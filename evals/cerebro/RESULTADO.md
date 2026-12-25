# O zylos de hoje na prova do segundo cérebro (F89.1)

Medido em 25/12/2026, antes do 89.2, com os embeddings locais de palavras (`zylos_rag::Hash`), sem modelo de linguagem.
Para repetir: `cargo test -p zylos-regua-cerebro --test hoje -- --nocapture`.

A prova é um escritório fictício: 42 textos de 6 clientes, 137 fatos e 120 perguntas. Cada fato mora em um texto só, então a origem certa é única. Dois clientes têm o mesmo nome de propósito.

- **acerto@5**: todas as origens da pergunta entre os 5 primeiros achados.
- **mistura de cliente**: perguntas em que os 10 primeiros achados trazem texto de outro cliente. O alvo do 89.4 é zero.

|---|---|---|---|---|---|
| tudo junto | conflito | 0.53 | 0.73 | 0.67 | 0.53 |
| tudo junto | mudou | 0.13 | 0.87 | 0.43 | 0.67 |
| tudo junto | sem_resposta | 0.00 | 0.00 | 0.00 | 0.60 |
| tudo junto | um_assunto | 0.40 | 0.94 | 0.63 | 0.54 |
| tudo junto | varios | 0.63 | 0.74 | 0.79 | 0.51 |
| tudo junto | geral | 0.46 | 0.83 | 0.66 | 0.56 |
| documentos | conflito | 0.27 | 0.00 | 0.30 | 1.00 |
| documentos | mudou | 0.07 | 0.40 | 0.23 | 1.00 |
| documentos | sem_resposta | 0.00 | 0.00 | 0.00 | 1.00 |
| documentos | um_assunto | 0.31 | 0.34 | 0.32 | 1.00 |
| documentos | varios | 0.37 | 0.03 | 0.45 | 1.00 |
| documentos | geral | 0.29 | 0.19 | 0.35 | 1.00 |
| lembranças | conflito | 0.00 | 0.00 | 0.00 | 0.87 |
| lembranças | mudou | 0.00 | 0.00 | 0.00 | 0.93 |
| lembranças | sem_resposta | 0.00 | 0.00 | 0.00 | 0.90 |
| lembranças | um_assunto | 0.03 | 0.06 | 0.04 | 0.83 |
| lembranças | varios | 0.06 | 0.00 | 0.06 | 0.97 |
| lembranças | geral | 0.03 | 0.02 | 0.03 | 0.90 |

O que a tabela diz:
- "Tudo junto" é uma linha de base, não algo que o zylos faça hoje: documentos e lembranças ficam em buscas separadas, e cada uma sozinha acha pouco.
- Quando um valor mudou, o texto certo quase sempre está entre os 5 primeiros (0,87), mas raramente é o primeiro (0,13).
- Nenhum lugar separa os clientes.

Fica de fora a busca de conversas, que mora no gateway e só atende a pessoa. A nota das respostas, com modelo de verdade, entra aqui antes do 89.2.
