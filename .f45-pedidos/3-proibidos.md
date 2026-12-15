# F45.7 — lista de termos proibidos (keep-out) conferida nas saídas e no CI

O repositório é PÚBLICO: a lista do CI não pode conter os termos em claro. Por isso a lista aceita termos em claro (uso local, fora do repositório) e impressões SHA-256.

Anexos: `crates/zylos-documentos/src/lib.rs`, `xtask/src/main.rs`, `xtask/src/olhar.rs` (exemplo de checagem de PR no xtask), `.github/workflows/ci.yml` (só o job que roda `cargo xtask olhar` ou `aneis`, para copiar a forma), e `apps/zylos-cli/src/documentos.rs` se já existir (do pedido 1).

## O que fazer
1. `crates/zylos-documentos/src/proibidos.rs` (novo):
   - `pub fn normalizar(t: &str) -> Vec<String>`: palavras em minúsculas, sem acento, separando em tudo que não é letra/dígito.
   - `pub fn impressao(termo: &str) -> String`: `sha256:` + hex do SHA-256 de `normalizar(termo).join(" ")`.
   - `pub struct Lista` com `pub fn ler(texto: &str) -> Lista`: uma entrada por linha; linhas vazias e começadas por `#` ignoradas; `sha256:<64 hex>` entra como impressão; o resto é termo em claro (guarde a impressão dele e o texto, para mostrar o termo só quando ele veio em claro). Termo com mais de 6 palavras é ignorado.
   - `pub struct Achado { pub linha: usize /* 1-based */, pub termo: Option<String> /* None se veio por impressão */, pub impressao: String }` e `pub fn conferir(&self, texto: &str) -> Vec<Achado>`: para cada linha do texto, monte as sequências de 1 a 6 palavras seguidas (`normalizar`) e compare a impressão com a lista. Um achado por (linha, termo).
   - Testes: termo em claro acha com acento/maiúsculas diferentes ("José Silva" acha "jose  SILVA"); impressão acha sem o termo aparecer na lista; palavra parcial não acha ("ana" não acha em "banana"); comentário e linha vazia ignorados.
2. CLI: em `apps/zylos-cli/src/documentos.rs`, ação `Proibidos { lista: PathBuf, alvos: Vec<PathBuf> }`: confere arquivos (ou pastas, todos os `.md`/`.txt`/`.rs` dentro) e sai com erro se achar; mostra `arquivo:linha` e o termo só quando veio em claro (senão "termo da lista (impressão)").
3. CI: `cargo xtask proibidos` (novo `xtask/src/proibidos.rs`): lê `.github/proibidos.sha256` (só impressões; se não existir, passa), pega as linhas ACRESCENTADAS no diff do PR (`git diff --unified=0 <base>...HEAD`, base de `GITHUB_BASE_REF` ou `origin/master`) e falha listando `arquivo:linha` (nunca o termo). Ligue no `main.rs` do xtask e num passo do job do CI que já roda o `olhar`. Crie `.github/proibidos.sha256` com só um comentário explicando o formato e `zylos-cli documentos proibidos` / `impressao` para gerar linhas (não ponha termo nenhum). Acrescente a ação `Impressao { termo: String }` no CLI, que imprime `impressao(termo)`.
4. Saída do agente: `zylos-agente` não depende de zylos-documentos; NÃO mexa no agente neste pedido.
