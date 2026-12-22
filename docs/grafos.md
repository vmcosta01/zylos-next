# Grafos (F25.1c)

Um grafo é um fluxo de trabalho explícito: nós que leem e escrevem um estado comum, arestas
fixas ou condicionais entre eles, e um checkpoint gravado depois de cada passo. É o mesmo
modelo do LangGraph, escrito em Rust no crate `zylos-grafo`, com uma API HTTP no gateway e
uma tela no cockpit (aba **Grafos**).

## O que dá para fazer

- **Estado com redutores.** Cada campo diz como recebe as escritas: `substituir` (padrão),
  `acrescentar` (listas), `somar` (números) ou `juntar` (objetos).
- **Passos em paralelo.** Os nós prontos no mesmo passo rodam juntos; as escritas são
  aplicadas na ordem dos nomes, então o resultado é sempre o mesmo.
- **Checkpoints e time-travel.** Todo passo vira um checkpoint com pai. Dá para listar o
  histórico, voltar a qualquer ponto, editar o estado e continuar dali. A continuação vira um
  ramo novo; o ramo antigo fica guardado.
- **Pessoa no meio.** Parar antes ou depois de um nó (`interromper_antes`, `interromper_depois`)
  ou de dentro dele (nó `humano`). A execução continua com a resposta.
- **Subgrafos.** Um grafo compilado é um nó de outro grafo.
- **Memória de longo prazo.** Um armazém por tenant, separado por espaço (`usuarios/ana`),
  compartilhado entre threads e grafos. A busca usa os embeddings do F22 quando existem e
  as palavras em comum sempre.
- **Streaming.** Os eventos de cada passo (início, fim, estado, interrupção, avisos dos nós)
  saem por SSE.

## Grafo declarativo (JSON)

Pela API e pela tela o grafo é um JSON. Os tipos de nó:

| Tipo | O que faz |
| --- | --- |
| `modelo` | Uma chamada ao modelo do `bot`, com `prompt` e `sistema` (campos do estado entre chaves são preenchidos). Grava o texto em `saida`. |
| `bot` | Uma execução completa do bot (ferramentas, políticas e aprovações) com a `tarefa`. |
| `definir` | Escreve `valores` fixos no estado. |
| `humano` | Para e pergunta; a resposta vai para `campo`. |
| `subgrafo` | Roda outro grafo salvo. |
| `lembrar` | Grava `valor` no armazém, em `espaco`/`chave`. |
| `recordar` | Busca `consulta` no armazém e grava os achados em `saida`. |

As arestas são simples (`{"de": "a", "para": "b"}`) ou condicionais, com regras por campo
(`igual`, `contem`, `existe`, `maior`, `menor`) e um `senao`. `"fim"` termina.

```json
{
  "nos": {
    "escrever": {"tipo": "modelo", "bot": "assistente", "prompt": "Escreva um parágrafo sobre {tema}.", "saida": "texto"},
    "aprovar": {"tipo": "humano", "pergunta": "Publicar este texto? {texto}", "campo": "ok"}
  },
  "entrada": "escrever",
  "arestas": [
    {"de": "escrever", "para": "aprovar"},
    {"de": "aprovar", "se": [{"campo": "ok", "igual": "não", "para": "escrever"}], "senao": "fim"}
  ]
}
```

Os tokens de entrada e saída de todos os nós `modelo` somam em `tokens_entrada` e
`tokens_saida`.

## API

Todas as rotas ficam em `/api/v1`, por tenant.

| Rota | O que faz |
| --- | --- |
| `GET/POST /grafos` | Lista e cria (`{"nome", "grafo"}`). O grafo é validado ao salvar. |
| `GET/PUT/DELETE /grafos/:id` | Lê (com o desenho), troca e apaga. |
| `GET/POST /grafos/:id/threads` | Lista as threads e inicia uma (`{"entrada", "thread"?, "limite_passos"?}`, responde 202 e roda em segundo plano; 409 se a thread já está rodando). |
| `GET /grafos/:id/threads/:t` | Estado atual, situação e próximo passo. |
| `GET /grafos/:id/threads/:t/historico` | Todos os checkpoints, com pai e ramo. |
| `GET /grafos/:id/threads/:t/eventos` | SSE dos eventos. |
| `POST /grafos/:id/threads/:t/estado` | Edita o estado num checkpoint (time-travel). |
| `POST /grafos/:id/threads/:t/retomar` | Continua: `{"resposta"?, "checkpoint"?, "limite_passos"?}`. |
| `POST /grafos/:id/threads/:t/cancelar` | Para a execução. |
| `GET/PUT/DELETE /grafos-memoria` | Busca (`?espaco=&consulta=`), grava e apaga na memória de longo prazo. |

## Na tela

A aba **Grafos** do cockpit cria o grafo pelo JSON, inicia threads, responde às
interrupções e mostra a linha do tempo dos checkpoints, com os ramos recuados. Escolher um
checkpoint mostra o estado; editar e continuar cria o ramo novo.

## Em Rust

```rust
use zylos_grafo::{nof, Grafo, GuardiaoNaMemoria, Opcoes, FIM};

let g = Grafo::novo()
    .no_fn("dobrar", nof!(|e, _c| async move { Ok(json!({"n": e["n"].as_i64().unwrap_or(0) * 2}).into()) }))
    .entrada("dobrar")
    .aresta("dobrar", FIM)
    .compilar(Arc::new(GuardiaoNaMemoria::default()))?;
let r = g.invocar("thread-1", json!({"n": 21}), Opcoes::default()).await?;
```

`zylos_grafo::prontos` traz `NoModelo`, `NoFerramentas`, `rota_ferramentas` e `react`. O
`GuardiaoEmPasta` grava os checkpoints em disco; o `ArmazemEmPasta`, a memória longa.

## Comparação com o LangGraph

Os 5 padrões dos tutoriais oficiais (ReAct, pessoa no meio, reflexão, planejar e executar,
supervisor) estão em `crates/zylos-grafo/tests/exemplos_langgraph.rs` e no benchmark
`bench_grafo`: mesmos resultados que o LangGraph 1.2.24 e 1.034 tokens de entrada somados
contra 1.040. Veja `docs/benchmarks/README.md`, seção 3.
