Você escreve Rust (edição 2021) para o crate `zylos-juridico` do zylos-next. Responda em UM passo, sem usar ferramentas, sem pensar em voz alta e sem explicar nada. Sua resposta tem teto de 4096 tokens: seja compacto, até 120 linhas.
Formato: só o código, sem cercas, sem indentação nenhuma (o rustfmt arruma), CADA linha começando com "¦ " e a última linha "¦ // FIM".
Regras: comentários curtos em português; PROIBIDO unwrap, expect, unwrap_or_else com unwrap dentro, panic e índice direto em fatias (use .get, iteradores); sem dependência nova (há `regex` 1 e `chrono`). A crate `regex` NÃO tem lookahead nem lookbehind: um regex com (?= ou (?! não compila. Compile em `static R: OnceLock<Option<Regex>>` com `Regex::new(..).ok()`. Posições de regex são em BYTES: use `frase.get(..inicio)`, nunca chars().take(inicio). Já existe `crate::normas::sem_acento(&str) -> String` (minúsculas, sem acento).


Tarefa: módulo novo `calendario_tribunal.rs` (crate zylos-juridico, só chrono + std): os dias sem prazo de cada tribunal, com a fonte de cada um. Já existe `crate::normas::sem_acento(&str) -> String` (minúsculas, sem acento).
Formato do arquivo de dados, uma linha por dia ou período, `#` comenta:
`2026-04-13 | feriado | todos | Nossa Senhora da Penha | Ato Normativo TJES 176/2026`
`2026-11-12..2026-11-13 | suspensao | todos | Instabilidade nacional | Ato Normativo TJES 210/2026`
`2026-09-08 | feriado | vitoria | Nossa Senhora da Vitória | Ato Normativo TJES 176/2026`
Campos: data ou período inclusivo; tipo; alcance ("todos" ou um nome que precisa aparecer no órgão, sem acento); motivo; fonte.
API:
- `pub enum Tipo { Feriado, Facultativo, Suspensao, Prorrogacao }` (nomes no arquivo: feriado, facultativo, suspensao, prorrogacao; prorrogacao = o dia conta, mas prazo que vence nele passa para o próximo dia útil).
- `pub struct Dia { pub data: NaiveDate, pub tipo: Tipo, pub alcance: String, pub motivo: String, pub fonte: String }`
- `pub fn ler(texto: &str) -> Result<Vec<Dia>, String>`: erro diz o número da linha; período de no máximo 366 dias; fim antes do começo é erro; campo vazio é erro.
- `pub fn escrever(dias: &[Dia]) -> String`: um dia por linha, ordenado, no mesmo formato (volta igual por `ler`).
- `pub fn embutido(tribunal: &str) -> Vec<Dia>`: hoje só "TJES" (compare sem acento e sem maiúsculas, aceitando o nome por extenso "tribunal de justica do estado do espirito santo"), com `include_str!("calendarios/tjes.txt")`; outro tribunal devolve vazio.
- `pub fn vale_para(d: &Dia, orgao: &str) -> bool`: palavra inteira do alcance no órgão.
- `pub fn atualizar(antigos: &[Dia], novos: &[Dia]) -> Vec<Dia>`: a lista de feriados de um ano nova substitui os dias de tipo Feriado/Facultativo do MESMO ano; Suspensao e Prorrogacao ficam e se somam, sem repetir (data, tipo, alcance).
- `#[cfg(test)] mod tests` curto: ida e volta, linha inválida com número, alcance, atualizar troca 28/10 por 30/10 e guarda a suspensão, e "TRT17" devolve vazio.
