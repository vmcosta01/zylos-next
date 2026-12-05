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
  Depois dos arquivos, no máximo 5 linhas de notas (suposições feitas). Seja conciso: no máximo ~450 linhas no total.

TAREFA:
Item F39.4 (inspirado no ginásio de memória do manifold): avaliar políticas de memória com testes objetivos, repetíveis e sem custo de modelo, para comparar opções com números.

Crie a crate `crates/zylos-memgym` (eu registro no workspace; Cargo.toml usa `version.workspace = true` etc., deps: serde, serde_json, thiserror; lints.workspace = true; `[[bin]] name = "zylos-memgym" path = "src/main.rs"`). Arquivos: `Cargo.toml`, `src/lib.rs`, `src/main.rs`.
lib.rs:
- `pub struct Knobs { pub limite_prompt: usize /*chars no prompt, padrão 4000*/, pub peso_recencia: f64 /*0.5*/, pub peso_tipo: f64 /*0.3*/, pub usos_para_promover: u32 /*3*/, pub dias_para_podar: u32 /*30*/ }` com `Default` (esses são os valores atuais do 34.20).
- Simulador determinístico de memória em três camadas (bruto, wiki por tópico, skills promovidas): `Memoria::gravar(item)`, `recuperar(consulta, k) -> Vec<Id>` (pontuação = sobreposição de palavras inteiras + peso_recencia*recência + peso_tipo*(tipo prioritário)), `usar(id)` (contador de usos; ao chegar em usos_para_promover vira skill), `podar(dia_atual)` (remove bruto não usado há mais de dias_para_podar, nunca remove preferência/decisão nem skill), `salvar()->String` / `carregar(&str)` em JSON (restart). Itens têm: id, dia, tipo (preferencia, decisao, descoberta, problema, fato), topico, texto.
- Suíte fixa `pub fn suite() -> Vec<Cenario>`, gerada por um PRNG próprio simples (xorshift64 com semente fixa, nada de rand), com pelo menos 6 cenários: fato antigo importante que precisa sobreviver à poda; preferência que deve aparecer no prompt mesmo com muito ruído novo; descoberta usada várias vezes que vira skill; distratores com substring (consulta "log" não pode casar "login": casamento por palavra inteira); valor que mudou (o mais novo tem de vir antes); paridade de restart (salvar+carregar no meio dá o mesmo resultado).
- `pub struct Scorecard { recall_at_5: f64, tokens_prompt_medio: f64, sobreviveu_poda: f64, paridade_restart: bool, nota: f64, rejeitado: Option<String> }`. Guardrails que REJEITAM o candidato: paridade_restart falsa, sobreviveu_poda < 1.0, ou tokens médios > 1.5x os do padrão. nota = recall_at_5 - 0.1 * (tokens/tokens_padrao).
- `pub fn avaliar(k: &Knobs) -> Scorecard`.
- `pub fn sweep(inicial: Knobs, passadas: usize) -> ResultadoSweep`: descida coordenada — para cada knob, testa uma grade fixa de valores, troca só se a nota for ESTRITAMENTE maior (empate mantém o valor atual), registra cada tentativa. `ResultadoSweep { inicial, final_, scorecard_inicial, scorecard_final, tentativas: Vec<Tentativa> }` serializável.
main.rs: `zylos-memgym sweep [--saida DIR] [--passadas N]` grava `DIR/sweep-summary.json` (padrão DIR=target/memgym) mesmo se alguma tentativa for rejeitada, imprime resumo de 5 linhas; `zylos-memgym avaliar` imprime o scorecard do padrão em JSON. Parse de argumentos à mão (sem clap). Código de saída 0.
Testes: suíte é determinística (avaliar 2x dá JSON idêntico); casamento por palavra inteira; empate mantém o default (knob que não muda a nota não muda); guardrail rejeita knobs que podam preferência (dias_para_podar irrelevante pois nunca poda preferência — teste com um knob extremo que estoura tokens); sweep nunca termina com nota menor que a inicial.
