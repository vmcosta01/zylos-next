Você é um engenheiro Rust sênior escrevendo código para o zylos-next (workspace Rust, edição 2021, rust-version 1.82). Regras obrigatórias:
- Só Rust. Identificadores, comentários e mensagens em português do Brasil (sem acento em identificadores). Comentários curtos, só onde o porquê não é óbvio.
- Sem `unsafe`, sem `unwrap()`/`expect()` fora de testes; erros com `thiserror` ou `Result<_, String>` simples.
- Só estas dependências externas (já no workspace): serde, serde_json, thiserror, chrono, sha2, hex, rusqlite 0.32 (bundled), tempfile e proptest (só dev), tokio. Nada de crate nova.
- Determinístico e sem rede: testes não podem depender de internet, relógio real (injete o tempo) nem de chave de API.
- Nada de dados pessoais, nomes de pessoas reais, caminhos de máquina, e-mails ou chaves no código ou nos testes (o repositório é público).
- O código tem de compilar sem avisos do clippy (`clippy::all`).
- Responda SÓ com os arquivos completos, cada um assim:
### ARQUIVO: caminho/relativo/ao/repo.rs
```rust
...conteúdo completo...
```
  Depois dos arquivos, no máximo 5 linhas de notas (suposições feitas). Seja conciso: no máximo ~300 linhas no total.

TAREFA:
Item F39.4 (ginásio de memória, sem modelo e sem rede). Outro colega escreve `crates/zylos-memgym/src/lib.rs`, que declara `pub mod sweep;` e expõe: `pub struct Knobs { pub limite_prompt: usize, pub peso_recencia: f64, pub peso_tipo: f64, pub usos_para_promover: u32, pub dias_para_podar: u32 }` (Default, Clone, Debug, PartialEq, Serialize, Deserialize; padrões 4000, 0.5, 0.3, 3, 30), `pub struct Scorecard { pub recall_at_5: f64, pub tokens_prompt_medio: f64, pub sobreviveu_poda: f64, pub paridade_restart: bool, pub nota: f64, pub rejeitado: Option<String> }` (mesmos derives) e `pub fn avaliar(k: &Knobs) -> Scorecard` (determinística).
Escreva SÓ `crates/zylos-memgym/src/sweep.rs` e `crates/zylos-memgym/src/main.rs`:
sweep.rs: `pub struct Tentativa { pub knob: String, pub valor: String, pub scorecard: Scorecard, pub aceita: bool }`, `pub struct ResultadoSweep { pub inicial: Knobs, pub final_: Knobs, pub scorecard_inicial: Scorecard, pub scorecard_final: Scorecard, pub tentativas: Vec<Tentativa> }` (Serialize), `pub fn sweep(inicial: Knobs, passadas: usize) -> ResultadoSweep`: descida coordenada — em cada passada, para cada knob, testa uma grade fixa (limite_prompt: 2000, 3000, 4000, 6000; peso_recencia: 0.0, 0.25, 0.5, 0.75, 1.0; peso_tipo: 0.0, 0.15, 0.3, 0.6; usos_para_promover: 2, 3, 5; dias_para_podar: 7, 14, 30, 60); candidato rejeitado (scorecard.rejeitado Some) nunca é aceito; troca só se a nota for ESTRITAMENTE maior (empate mantém o atual); registra cada tentativa; para cedo se uma passada não muda nada. Testes: nota final >= inicial; empate mantém (rode duas vezes e compare final_ == final_; e confira que nenhuma tentativa aceita tem nota <= à do atual daquele momento); determinístico (JSON idêntico em duas rodadas).
main.rs: `zylos-memgym sweep [--saida DIR] [--passadas N]` grava `DIR/sweep-summary.json` (padrão DIR=target/memgym, passadas 3) e imprime resumo de 5 linhas (nota inicial, final, knobs que mudaram, tentativas, rejeitadas); `zylos-memgym avaliar` imprime o scorecard padrão em JSON; sem argumento ou desconhecido imprime uso e sai com 2. Parse à mão. Erros de IO: mensagem e saída 1.
