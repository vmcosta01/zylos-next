# Benchmarks

Testes que você pode rodar de novo na sua máquina: a extração de texto do rastreador
contra o crawl4AI, o laço do agente e os grafos contra o LangGraph e o code mode contra chamadas diretas. Os números abaixo foram medidos em
29/11/2026 numa máquina Linux de nuvem (contêiner, sem GPU). Eles servem para comparar as
ferramentas no mesmo trabalho, não como números absolutos.

## Resumo

| O que | Zylos | Concorrente |
| --- | --- | --- |
| Extração do texto principal (F1 por palavras, 60 páginas) | **0,977** | crawl4AI: 0,860 bruto, 0,935 com filtro |
| Frases de menu, rodapé e anúncio que vazam por página | **2,0** | crawl4AI: 17,8 bruto, 7,4 com filtro |
| Páginas por segundo | 27 (HTTP simples) | crawl4AI: 7,0 (navegador) |
| Tempo do framework por tarefa do agente (mediana) | **1,98 ms** | LangGraph: 10,3 ms |
| Memória com 10 bots carregados e parados | **20 MB** | LangGraph: 121 MB |
| 10 execuções ao mesmo tempo | **14 ms** | LangGraph: 1.070 ms (veja as ressalvas) |
| Tokens de entrada por tarefa (medido de novo em 01/12/2026, F25.2) | **223** (era 350) | LangGraph: 226 |
| 5 padrões de grafo dos tutoriais do LangGraph, tokens de entrada somados (F25.1c) | **1.034**, mesmos resultados | LangGraph: 1.040 |

## 1. Extração de texto: Zylos contra crawl4AI

**O corpus.** `scripts/gerar_corpus.py` gera 60 páginas HTML (semente 42). Cada uma tem um
texto principal conhecido no meio do que um site real tem em volta: menu, banner de cookies,
barra lateral, "leia também", comentários, anúncios e rodapé. O texto principal vai para
`verdade/<pagina>.txt`, e cada frase do entorno leva um marcador único (`ENTORNO-...`).

**A medida.** `scripts/comparar.py` compara o Markdown de cada ferramenta com a verdade por
palavras (precisão, revocação e F1) e conta quantos marcadores do entorno vazaram.

| Ferramenta | F1 | Precisão | Revocação | Entorno vazado por página | Páginas/s |
| --- | --- | --- | --- | --- | --- |
| Zylos (`zylos-cli crawl`) | **0,977** | **0,967** | 0,987 | **2,02** | **27** |
| crawl4AI 0.9.6, Markdown bruto | 0,860 | 0,759 | **1,000** | 17,8 | 7,0 |
| crawl4AI 0.9.6, "fit" (PruningContentFilter) | 0,935 | 0,880 | **1,000** | 7,35 | 7,0 |

O crawl4AI não perde nada do texto principal (revocação 1,0), mas leva junto muito do que
está em volta. O Zylos perde um pouco (revocação 0,987) e leva bem menos lixo, que é o que
pesa quando o texto vai para o contexto de um modelo.

### Como rodar

```bash
python3 docs/benchmarks/scripts/gerar_corpus.py /tmp/corpus 60 42
(cd /tmp/corpus/site && python3 -m http.server 8765) &

cargo build --release -p zylos-cli
python3 docs/benchmarks/scripts/crawl_zylos.py http://127.0.0.1:8765/ /tmp/saida/zylos target/release/zylos-cli

pip install crawl4ai==0.9.6 && crawl4ai-setup
python3 docs/benchmarks/scripts/crawl_crawl4ai.py http://127.0.0.1:8765/ /tmp/saida/c4a-bruto /tmp/saida/c4a-fit

python3 docs/benchmarks/scripts/comparar.py /tmp/corpus/verdade \
  zylos=/tmp/saida/zylos crawl4ai-bruto=/tmp/saida/c4a-bruto crawl4ai-fit=/tmp/saida/c4a-fit
```

`crawl_zylos.py` liga `ZYLOS_WEB_PERMITIR_PRIVADOS=1`, porque o rastreador recusa endereços
locais por padrão.

## 2. Laço do agente: Zylos contra LangGraph

**O trabalho.** Os dois agentes recebem 30 contas ("Quanto é 17 * 23?") e têm uma
ferramenta de calcular. O provedor é falso (`tests/zylos-e2e/examples/modelo_falso.rs`, em Rust, no formato OpenAI) e
segue sempre o mesmo roteiro: na primeira volta pede a ferramenta, na segunda responde. Com
atraso zero no provedor, todo o tempo medido é do framework: montar o pedido, chamar a
ferramenta, guardar o estado e transmitir os eventos. O provedor também conta os
caracteres que recebe, e daí sai a estimativa de tokens (caracteres / 4).

- **Zylos:** `tests/zylos-e2e/examples/bench_agente.rs` sobe o gateway inteiro no mesmo
  processo, com 10 bots e execução durável em SQLite, e roda cada tarefa por
  `POST /api/v1/agui/:bot/run`, lendo o stream AG-UI até o fim.
- **LangGraph:** `scripts/agente_langgraph.py` usa `create_react_agent` (langgraph 1.2.24,
  langchain-openai 1.8.5) com uma ferramenta `calcular`, chamado direto em Python, sem
  servidor HTTP e sem persistência.

| Medida | Zylos | LangGraph |
| --- | --- | --- |
| Tempo por tarefa, mediana | **1,98 ms** | 10,3 ms |
| Tempo por tarefa, p95 | **3,09 ms** | 11,2 ms |
| Tempo até o primeiro texto, mediana | 1,83 ms | não medido |
| 10 execuções ao mesmo tempo, total | **14 ms** | 1.070 ms |
| Memória com os bots parados | **20,3 MB** (10 bots) | 121 MB (1 agente) |
| Memória depois das tarefas | **25,5 MB** | 125 MB |
| Tokens de entrada estimados por tarefa | **223** (350 antes do F25.2) | 226 |
| Respostas certas | 30/30 | 30/30 |

O Zylos faz mais trabalho por tarefa que o LangGraph (HTTP, stream de eventos, checkpoint em
disco) e ainda assim gasta cerca de 5 vezes menos tempo e 6 vezes menos memória.

### Como rodar

```bash
cargo run --release -p zylos-e2e --example modelo_falso -- 8766 &

cargo run --release -p zylos-e2e --example bench_agente -- http://127.0.0.1:8766/v1 30 10

pip install langgraph==1.2.24 langchain-openai==1.8.5 psutil
python3 docs/benchmarks/scripts/agente_langgraph.py http://127.0.0.1:8766/v1 30 10
```

Os dois últimos argumentos são o número de tarefas em sequência e o de execuções ao mesmo
tempo. `modelo_falso -- 8766 --atraso-ms 300` simula a latência de um provedor real.

## 3. Grafos: os 5 padrões dos tutoriais do LangGraph

**O trabalho.** Os cinco padrões que os tutoriais oficiais do LangGraph ensinam, montados nos
dois motores com os mesmos prompts e contra o mesmo provedor falso, que responde por papel
(`[papel:redator]`, `[papel:critico]` etc. no prompt de sistema):

- **ReAct:** modelo ⇄ ferramenta `calcular` até responder.
- **Humano no meio:** o mesmo, parando antes da ferramenta; a execução continua do checkpoint.
- **Reflexão:** escrever → criticar → reescrever até a crítica aprovar.
- **Planejar e executar:** um plano de 3 passos, um passo por volta, e um resumo no fim.
- **Supervisor:** o supervisor escolhe o pesquisador, depois o escritor, depois termina.

- **Zylos:** `tests/zylos-e2e/examples/bench_grafo.rs`, sobre o `zylos-grafo` (Rust).
- **LangGraph:** `scripts/grafos_langgraph.py` (langgraph 1.2.24, `StateGraph`,
  `MemorySaver`, `create_react_agent`, `ToolNode`, `interrupt_before`).

| Padrão | Pedidos ao modelo | Tokens Zylos | Tokens LangGraph | Resultado |
| --- | --- | --- | --- | --- |
| ReAct | 2 | **222** | 225 | igual ("Dá 391.") |
| Humano no meio | 2 | **222** | 225 | igual |
| Reflexão | 4 | 158 | 158 | igual ("rascunho 2") |
| Planejar e executar | 5 | 196 | 196 | igual (3 feitos e o resumo) |
| Supervisor | 5 | 236 | 236 | igual |
| **Soma** | 18 | **1.034** | 1.040 | 5/5 |

Nos padrões com ferramenta o Zylos manda menos porque o esquema e a descrição vão enxutos e
o nome vai curto (a mesma economia do F25.2, agora também nos nós do grafo). Nos outros três
o pedido é só o prompt do nó, e os dois motores mandam exatamente os mesmos caracteres: não
há o que cortar sem mudar o prompt. Medido em 02/12/2026.

### Como rodar

```bash
cargo run -p zylos-e2e --example modelo_falso -- 8790 &
cargo run -p zylos-e2e --example bench_grafo -- http://127.0.0.1:8790/v1
python3 docs/benchmarks/scripts/grafos_langgraph.py http://127.0.0.1:8790/v1
```

## 4. Code mode: programa contra chamadas diretas

O exemplo `11_codigo_modo` mede o code mode (F30, `docs/codigo-modo.md`). São 20 tarefas
sobre ferramentas falsas e determinísticas (`loja.*`, `clima.agora`, `cambio.cotacao`), com
resposta conhecida: 5 de um passo, 10 de vários passos e 5 com dados grandes. Cada tarefa roda
duas vezes com o mesmo modelo, uma só com as ferramentas (direto) e outra com
`programa.executar` ligado (programa). A tabela compara as medianas de tokens de entrada,
turnos do modelo, tempo e acerto, por grupo.

A meta da F30 é, nas tarefas de vários passos e de dados grandes, −50% de tokens de entrada,
−30% de turnos e −25% de tempo sem perder acerto, e no máximo +10% de tokens nas tarefas de
um passo. Os números com modelos reais saem do teste noturno (`noturno.yml`, 6 tarefas) e
entram aqui quando forem medidos.

```bash
# Sem modelo: confere que os dois modos acertam a tarefa 6 com um cérebro roteirizado.
cargo run -p zylos-exemplos --example 11_codigo_modo

# Com um bot de verdade (o mesmo do teste noturno):
ZYLOS_BOT=noturno ZYLOS_BENCH_TAREFAS=20 ZYLOS_BENCH_REPETICOES=3 \
  ZYLOS_BENCH_SAIDA=codigo-modo.json cargo run -p zylos-exemplos --example 11_codigo_modo
```

## Ressalvas

- **O corpus é sintético.** Ele foi feito para ter uma verdade conhecida, e o gerador foi
  escrito junto com o rastreador do Zylos. Sites reais variam mais. Rode as ferramentas nas
  páginas que importam para você antes de decidir.
- **O crawl4AI usa um navegador e o Zylos não.** O crawl4AI abre cada página num Chromium,
  o que custa velocidade mas executa JavaScript. O rastreador do Zylos usa HTTP simples; para
  páginas que só aparecem com JavaScript, o Zylos tem `navegador.*`, que não entrou nesta
  medida. A comparação de velocidade é, portanto, entre dois modos diferentes.
- **Tokens: o Zylos mandava 55% a mais; desde o F25.2 manda menos.** Na 1.0 eram 350 tokens
  por tarefa contra 226 do LangGraph. A economia de tokens (`crates/zylos-agente/src/economia.rs`,
  detalhes em `docs/agente.md`) levou a 223, medidos em 01/12/2026 com o LangGraph 1.2.24
  rodado de novo na mesma máquina (226,0). Com `ZYLOS_ECONOMIA_TOKENS=0` o Zylos volta a 350,
  o que confirma de onde veio a diferença. Num bot com as 13 ferramentas nativas, os
  esquemas que vão ao modelo caem de 5.658 para 3.651 caracteres por pedido
  (`cargo run -p zylos-agente --example descricoes_curtas`), antes do nome curto e do
  carregamento preguiçoso.
- **A concorrência do LangGraph parece alta demais.** Os 1.070 ms das 10 execuções ao mesmo
  tempo podem vir do pool de conexões do cliente HTTP em Python, e não do LangGraph em si.
  Leia esse número com cautela.
- **A memória não compara a mesma coisa.** No Zylos é o gateway inteiro com 10 bots; no
  LangGraph é o processo Python com um agente. As duas são o mínimo para cada um rodar.
- **Uma correção saiu deste benchmark.** Na primeira medida o Zylos levou 44 ms por tarefa.
  A causa era o servidor HTTP do gateway sem `TCP_NODELAY`: cada evento do stream esperava o
  ACK atrasado do TCP, uns 40 ms. O gateway agora liga `tcp_nodelay`, o que vale para
  qualquer cliente do stream, não só para o benchmark.
