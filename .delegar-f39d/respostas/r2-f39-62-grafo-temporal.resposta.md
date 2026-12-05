VEREDITO: reprovado

1. `crates/zylos-fatos/src/grafo.rs`, assinatura de `afirmar` e demais métodos: A spec exige `&mut self`. O código usa `&self` com `Mutex<Connection>`.
Correção: Remova o `Mutex`, use `conn: Connection` diretamente e troque `&self` por `&mut self` onde a spec pede.

2. `crates/zylos-fatos/src/grafo.rs`, teste `concorrencia`: A spec exige "cada uma com sua própria conexão `Grafo::abrir`". O teste cria um `Arc<Grafo>` compartilhado.
Correção: Passe apenas o `caminho` para as threads e chame `Grafo::abrir(&caminho)` dentro de cada thread.

3. `crates/zylos-fatos/src/grafo.rs`, `linha_para_fato` (índices): Índices hardcoded (`row.get(5)`, etc.) quebram se a query mudar.
Correção: Use `row.get("valido_desde")?` com nomes das colunas.

4. `crates/zylos-fatos/src/grafo.rs`, `ler_data`: Mapeia erro de parse para `rusqlite::Error::InvalidParameterName`, semanticamente incorreto.
Correção: Adicione uma variante `#[error("data invalida: {0}")] Data(String)` em `ErroGrafo` e use-a.

5. `crates/zylos-fatos/src/grafo.rs`, `fmt_data`: Função definida mas não usada em `afirmar` (formatação duplicada inline).
Correção: Substitua a formatação inline em `afirmar` por `fmt_data(&quando)`.

6. `crates/zylos-fatos/src/grafo.rs`, `em_memoria`: SQLite in-memory sem `?cache=shared` cria um banco isolado por conexão, inviabilizando testes concorrentes futuros se migrarem para memória.
Correção: Use `Connection::open("file::memory:?cache=shared")` ou documente a limitação.

7. `crates/zylos-fatos/src/grafo.rs`, lock do Mutex: Conversão manual de `PoisonError` para `SQLITE_BUSY` é frágil e mascara panics reais.
Correção: Elimine o `Mutex` conforme item 1; se mantiver, use `.unwrap()` ou propague erro adequado.