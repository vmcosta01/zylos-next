Tarefa de código Rust no repositório zylos-next (edição 2021). Responda com edições no formato
```
BUSCAR
<trecho exato que existe hoje, copiado do texto abaixo>
TROCAR
<trecho novo>
FIM
```
precedidas de uma linha `// ARQUIVO: <caminho>` antes de cada grupo de blocos do mesmo arquivo. Em TODO código, cada linha começa com "¦ " (barra quebrada + espaço), inclusive linhas vazias e linhas só com "}" ou "});". Os marcadores `// ARQUIVO:`, BUSCAR, TROCAR e FIM ficam sem "¦ ". Termine com a linha "ACABOU".

Escreva o código já simples: explícito e legível; retorno cedo; sem abstração ou comentário que não faz falta; nomes em português; mude só o necessário. Teste novo guarda comportamento, valor esperado escrito à mão.

## Contexto

Item F45.3 (bloco "portão" dos fluxos). Outra tarefa já criou em `crates/zylos-fluxos/src/portao.rs`:
```rust
pub const ARQUIVO_PADRAO: &str = "check.md";
pub enum Veredito { Passou, Reprovou(String) }
/// primeira linha não vazia: pass → Passou; fail: motivo → Reprovou(motivo); outra coisa → Err(mensagem)
pub fn avaliar(texto: &str) -> Result<Veredito, String>;
/// recusa vazio, absoluto e `..`; devolve relativo com `/`
pub fn caminho_relativo(arquivo: &str) -> Result<String, String>;
```
e o `para_dag` do fluxo passa para o orquestrador um nó com `subsystem: "portao"`, `action: "checar"` e payload `{"arquivo": "...", "pasta": "<pasta absoluta do projeto>"}` ou `{"texto": "..."}` (o `{{no.campo}}` do texto já vem preenchido pelo orquestrador antes de `rodar_no`). O crate do gateway já depende de `zylos_fluxos`.

Um nó que devolve `Err` faz o orquestrador marcar os nós seguintes como falhos ("unmet dependencies") — é isso que "para o fluxo ali".

## O que fazer

### 1. `apps/zylos-gateway/src/orchestrate_api.rs`

Em `rodar_no`, novo braço logo antes de `"laco" => rodar_laco(...)`:
```rust
        // F45.3: lê a checagem da etapa; `fail` para o fluxo aqui, com o motivo.
        "portao" => simples(rodar_portao(&payload)),
```
E a função (perto de `rodar_laco`, fora de qualquer impl):
```rust
/// F45.3: o texto vem do `texto` do bloco ou do arquivo de checagem dentro da `pasta` do fluxo.
fn rodar_portao(p: &Value) -> Result<Value, String>
```
Regras:
- `texto` (string não vazia depois de trim) tem prioridade.
- Senão: `pasta` obrigatória (string não vazia, senão Err "o portão precisa da pasta do fluxo"); `arquivo` = `p["arquivo"]` ou `zylos_fluxos::portao::ARQUIVO_PADRAO`, passado por `caminho_relativo` (Err vira `format!("arquivo do portão: {e}")`). Junte `Path::new(pasta).join(rel)`; `canonicalize` dos dois (pasta e arquivo); se o arquivo não começa com a pasta canonicalizada → Err "o arquivo do portão sai da pasta do fluxo". Leia com `std::fs::read_to_string`, mas recuse arquivo maior que 64 KiB (confira `metadata().len()` antes) com Err "o arquivo do portão passa de 64 KiB". Erro de leitura/canonicalize vira `format!("não consegui ler {rel}: {e}")`.
- `avaliar(texto)`: `Passou` → `Ok(json!({"veredito": "pass"}))`; `Reprovou(m)` → `Err(format!("portão reprovou: {m}"))`; `Err(e)` → `Err(e)`.

### 2. Teste de integração em `apps/zylos-gateway/tests/execucoes_api.rs`

Acrescente, logo depois da função de teste `fluxo_com_agentes_em_paralelo_condicao_e_ferramenta` (procure o fim dela pelo trecho de BUSCAR abaixo), o teste:
```rust
#[tokio::test]
async fn portao_reprovado_para_o_fluxo_e_mostra_o_motivo() { ... }
```
- `let d = pasta().await; let st = estado(d.path());` (helpers que já existem no arquivo; `d.path()` é um `&Path`).
- Crie `let proj = tempfile::tempdir().unwrap();` e grave `proj/etapas/01/check.md` = "fail: faltou citar a fonte\n" (crie a pasta com `std::fs::create_dir_all`).
- Nós (DagNode via `serde_json::from_value(json!([...]))`):
  `{"id": "checar", "subsystem": "portao", "action": "checar", "payload": {"arquivo": "etapas/01/check.md", "pasta": <proj como string>}}`,
  `{"id": "depois", "subsystem": "ferramenta", "action": "matematica.calcular", "payload": {"expressao": "1 + 1"}, "depends_on": ["checar"]}`.
- `executar_fluxo(&st, &nos, false).await.unwrap()`: `r.succeeded == 0`; `r.results[0].success == false` e `r.results[0].error` contém "faltou citar a fonte"; `r.results[1].success == false` (não rodou: dependência falhou) e o output dele é `Value::Null`.
- Depois regrave o check.md com "pass\n", rode de novo: `r.succeeded == 2`, `r.results[1].output["texto"] == "2"`.
- E com payload `{"arquivo": "../fora.md", "pasta": ...}`: o resultado 0 falha com erro contendo "arquivo do portão".

Use os nomes de campo que o teste vizinho usa (`r.succeeded`, `r.results[i].output`, `r.results[i].node_id`); o campo de erro do resultado é `error: Option<String>` e o de sucesso `success: bool`. `tempfile` já é dev-dependência do gateway.

### Trechos atuais para BUSCAR

orchestrate_api.rs:
```rust
        "laco" => rodar_laco(state, motor, node, &payload, saidas, ctx).await,
```
```rust
#[allow(clippy::too_many_arguments)]
async fn rodar_no(
```
(ponha `fn rodar_portao` logo ANTES desse `#[allow(clippy::too_many_arguments)]`).

O arquivo já tem `use serde_json::{json, Value};` (use `json!` e `Value` direto) e não importa `std::path::Path`: escreva `std::path::Path` por extenso.

tests/execucoes_api.rs (fim do teste vizinho):
```rust
    let fora = zylos_gateway::orchestrate_api::executar_fluxo(&st, &ruim, false)
        .await
        .unwrap_err();
    assert_eq!(fora[0].node_id, "a");
}
```
