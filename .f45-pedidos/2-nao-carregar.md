# T2 — F45.2 "Não carregue": a exclusão do contrato é aplicada pelo zylos, não só pedida ao modelo

Depende de T1 (`crates/zylos-agente/src/contrato.rs` já existe, com `normalizar` e `Contrato::excluido`).

Escreva o código já simples (parágrafo "Simplicidade desde o início" de .f45-pedidos/simplificador.md). Peça à GhostCLI só blocos de edição (BUSCAR/TROCAR), nunca arquivos inteiros.

## O que fazer
1. `crates/zylos-agente/src/contrato.rs`: extraia a regra de `excluido` para `pub fn casa(padrao: &str, caminho: &str) -> bool` (o método passa a chamá-la) e acrescente
   `pub fn chamada_bloqueada(padroes: &[String], argumentos: &serde_json::Value, pasta: Option<&std::path::Path>) -> Option<String>`:
   - `padroes` já vêm absolutos e normalizados (com `/`).
   - Junte todo texto dos argumentos (recursivo em objetos e listas). Para cada texto, teste ele inteiro e cada pedaço separado por espaço em branco, aspas (`"` `'`), `=`, `<`, `>`, `|`, `;`. Pedaço vira caminho candidato se tiver `/`, `\` ou `.`. Relativo junta com `pasta` (sem `pasta`, compara relativo mesmo). Normalize com `normalizar` e devolva o primeiro candidato que `casa` com algum padrão.
   - Assim pega `arquivos.ler {"caminho": "rascunhos/x.md"}` e também `shell {"comando": "cat rascunhos/x.md"}`.
2. `crates/zylos-agente/src/tipos.rs`: `Limites` ganha `pub nao_carregar: Vec<String>` (doc: F45.2, padrões absolutos que nenhuma ferramenta pode ler nesta execução; `#[serde(default, skip_serializing_if = "Vec::is_empty")]`), `LimitesPedidos` ganha o mesmo campo (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`, lembre do `deny_unknown_fields`), e `apertar` acrescenta (só soma, nunca tira) os do pedido.
3. `crates/zylos-agente/src/ganchos.rs`: `GovernancaComGanchos` ganha `pub nao_carregar: Vec<String>`; em `antes`, logo depois do piso de caminhos, se `contrato::chamada_bloqueada(...)` achar algo → `Veredito::Bloquear { motivo: format!("{PREFIXO_BLOQUEIO} {caminho} está na lista do que esta etapa não carrega (contrato da etapa)") }`. Vale para qualquer ferramenta (leitura também), em qualquer modo de permissão. `lib.rs::governanca_de` preenche com `e.limites.nao_carregar.clone()`. Atualize outros lugares que constroem `GovernancaComGanchos` (procure com grep).
4. Testes:
   - unitários em contrato.rs para `chamada_bloqueada` (caminho direto, comando de shell com o caminho, caminho fora da lista passa, `..` que volta para dentro da pasta excluída é pego).
   - teste do agente (veja como os testes existentes de zylos-agente montam um Agente com cérebro falso que pede ferramentas; ex.: procure `piso_caminhos` ou `Bloquear` nos testes): o modelo falso pede `arquivos.ler` de um arquivo excluído → a ferramenta NÃO roda, o resultado para o modelo diz que está bloqueado, e o conteúdo do arquivo nunca aparece nas mensagens da execução. Aceite do plano: "arquivo excluído nunca entra no contexto mesmo se pedido pelo modelo".
5. `cargo test -p zylos-agente` verde (e `cargo clippy -p zylos-agente --all-targets -- -D warnings`).
