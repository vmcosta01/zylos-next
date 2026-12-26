# Medições da 68.2 em 26/12/2026: sem tabela, conversas alternadas e núcleos

Rodada das 7h às 8h52 (Brasília), no mesmo PC das rodadas anteriores.

- **Máquina:** Intel i5-13420H, 23,7 GB de RAM, RTX 3050 Laptop de 6 GB.
- **Régua:** llama.cpp b13494 com CUDA, `-ngl 99 -c 20480 -np 1 --jinja`, 8 threads e `--cache-ram 0`, salvo onde indicado.
- **Bancada:** commit `fbe9111b`, em que as conversas do cenário C já diferem na primeira linha.
- **Proteção:** a mesma de 25/12. O vigia encerra o servidor a 85 °C, acima de 5.632 MB na placa, acima de 40 GB comprometidos ou com menos de 300 MB de RAM livre por 10 s.

## Conclusões

1. **O Qwen4 sem tabela abre sem erro no nosso llama.cpp, mas inventou fatos.** Errou 3 de 14 fatos raros; o Q4_K_M e o Q2_K_XL acertaram os 14.
2. **Guardar conversas na RAM resolve a troca entre duas conversas, se houver espaço.** Com 1.200 MiB couberam duas de 8 mil tokens; com 2.400 MiB, duas de 16 mil. Sem espaço, relê tudo.
3. **`-t 8` continua a melhor escolha.** Escreveu cerca de 36% mais rápido que `-t 4`.

## Sem tabela contra Q4_K_M e Q2_K_XL

São 50 tarefas: as 36 do corpus dourado, com limite de resposta de pelo menos 1.024 tokens, e 14 de fatos raros. Uma rodada, sem aquecimento. O arquivo está em `corpus.jsonl`.

| Categoria | Sem tabela (Q3_K_XL) | Q4_K_M | Q2_K_XL |
| --- | --- | --- | --- |
| **Fatos raros** | **11/14** | **14/14** | **14/14** |
| Aritmética | 6/6 | 6/6 | 6/6 |
| Classificação | 6/6 | 6/6 | 6/6 |
| Código Rust | 6/6 | 5/6 | 5/6 |
| Extração de JSON | 6/6 | 6/6 | 6/6 |
| Ferramenta | 6/6 | 6/6 | 6/6 |
| Resumo | 5/6 | 6/6 | 4/6 |
| **Total** | **46/50** | **49/50** | **47/50** |

| Medida | Sem tabela | Q4_K_M | Q2_K_XL |
| --- | --- | --- | --- |
| `--n-cpu-moe` | 36 | 36 | 32 |
| Leitura, mediana (tokens/s) | 49,0 | 33,9 | 62,2 |
| Escrita, mediana (tokens/s) | 19,5 | 19,8 | 22,7 |
| Memória máxima da placa | 4.143 MB | 4.929 MB | 5.151 MB |
| RAM livre mínima durante as tarefas | 1.231 MB | 839 MB | 1.049 MB |
| Tamanho em disco | 15,5 GB | 33,1 GB | 25,5 GB |

Cuidados com esta tabela:

- Os pedidos têm de 43 a 115 tokens. A leitura não serve para prever textos longos.
- O Q2 rodou com mais camadas na placa e com pausas para esfriar em todos os blocos. Parte da vantagem dele em velocidade pode vir disso.
- É uma rodada só, sem medida de variação.

### O que cada erro significa

- **Sem tabela, fatos raros:** atribuiu "Grande Sertão: Veredas" a Graciliano Ramos e "Os Sertões" a José de Alencar, e deu à Lei Maria da Penha o número 8.069/1990. Nos três casos, justificou com detalhes falsos.
- **Código Rust (Q4 e Q2):** a pergunta `codigo_rust-06` está errada. Ela exige `#[main]`, que não é um atributo da linguagem. Os dois responderam que nenhum atributo é necessário, o que está certo; o sem tabela "acertou" repetindo o erro da pergunta.
- **Resumo (sem tabela e Q2):** o verificador exige palavras exatas. Os três resumos reprovados não têm "trilha" ou "prazo", mas preservam a ideia principal.

Sem esses itens defeituosos, a diferença que sobra entre os modelos são os três fatos inventados. A amostra é pequena, e os modelos diferem também na compressão (Q3 contra Q4 e Q2). Por isso, o teste não prova que a causa é a falta da tabela.

### Corte por calor

Nas 36 tarefas seguidas, o sem tabela e o Q4 chegaram a 85 °C e foram cortados. Uma tarefa do sem tabela e 18 do Q4 ficaram sem resposta. Elas foram refeitas em blocos, com a placa a 62 °C ou menos no início de cada um, e o Q2 rodou todo assim. O placar usa a primeira resposta sem erro de conexão de cada tarefa. As tentativas cortadas continuam em `tarefas.jsonl`, com o campo `erro`.

## Alternar entre duas conversas (cenário C corrigido, Q4_K_M)

A pergunta 2 é a volta a uma conversa depois de usar a outra.

| Contexto | `--cache-ram` | Relidos na 2ª pergunta (X / Y) | Até a 1ª palavra (X / Y) |
| --- | --- | --- | --- |
| 8 mil | 0 | 9.077 / 9.105 | 53,4 s / 56,5 s |
| 8 mil | 1200 | **98 / 126** | **4,6 s / 2,6 s** |
| 16 mil | 0 | 18.112 / 18.113 | 95,2 s / 93,6 s |
| 16 mil | 1200 | 18.050 / 18.113 | 95,6 s / 97,9 s |
| 16 mil | 2400 | **125 / 126** | **6,4 s / 3,1 s** |

Com 1200, o teste de 16 mil veio depois do de 8 mil no mesmo servidor. Por isso a primeira leitura da conversa X reaproveitou 8.467 tokens; as segundas perguntas não reaproveitaram nada.

## Núcleos (cenário A, 8 mil tokens, Q4_K_M, 3 vezes cada)

| Opção | Leitura, mediana de 3 (tokens/s) | Escrita, mediana de 6 (tokens/s) |
| --- | --- | --- |
| `-t 4` | 185,9 | 15,1 |
| `-t 4 -tb 8` | 189,4 | 14,2 |
| `-t 8` | **203,3** | **20,6** |

A primeira leitura depois de abrir cada servidor foi mais lenta, perto de 120 tokens/s nas três opções. As opções rodaram nesta ordem, sem repetição alternada, então parte da diferença pode vir do estado do PC.

## O que não foi medido

- **Dois agentes com memória comprimida (`q8_0`):** o servidor abriu, mas faltava tempo para o teste. Não há velocidade nem comparação de respostas.
- **Lotes de 2048 e 4096** e **cache de especialistas:** não couberam na janela.
- **Qualidade em textos longos:** nesta rodada, os três modelos só receberam pedidos curtos.

## Arquivos

- `tarefas.jsonl`: cada tentativa, com resposta, tempos e acerto. Servidores com `m-` são da primeira passada; com `r-`, dos blocos com pausa.
- `corpus.jsonl`: as 50 tarefas.
- `segunda-pergunta.jsonl`: cenários A e C.
- `velocidade-servidor.csv`: leitura e escrita de cada pedido, do log do servidor.
- `recursos.csv`: RAM livre no início e no mínimo, placa, temperatura e frequência por passo.
