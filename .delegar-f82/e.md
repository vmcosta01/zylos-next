Você escreve Rust (edição 2021) para o crate `zylos-juridico` do zylos-next. Responda em UM passo, sem usar ferramentas, sem pensar em voz alta e sem explicar nada. Sua resposta tem teto de 4096 tokens: seja compacto, até 120 linhas.
Formato: só o código, sem cercas, sem indentação nenhuma (o rustfmt arruma), CADA linha começando com "¦ " e a última linha "¦ // FIM".
Regras: comentários curtos em português; PROIBIDO unwrap, expect, unwrap_or_else com unwrap dentro, panic e índice direto em fatias (use .get, iteradores); sem dependência nova (há `regex` 1 e `chrono`). A crate `regex` NÃO tem lookahead nem lookbehind: um regex com (?= ou (?! não compila. Compile em `static R: OnceLock<Option<Regex>>` com `Regex::new(..).ok()`. Posições de regex são em BYTES: use `frase.get(..inicio)`, nunca chars().take(inicio). Já existe `crate::normas::sem_acento(&str) -> String` (minúsculas, sem acento).


Tarefa: módulo novo `feriados_tjes.rs` (crate zylos-juridico; pode usar regex, chrono, std e `crate::calendario_tribunal::{Dia, Tipo}`), que lê o HTML da página "Feriados do ano" do TJES. Sem rede: recebe o texto.
HTML real:
<section class="vigente" data-ano="2026" aria-labelledby="fer-ano-2026"><h2 id="fer-ano-2026">Feriados de 2026</h2><p class="fonte">Ato Normativo nº 176/2026, publicado no e-Diário em 30/09/2026</p><div class="meses"><div class="mes"><h3>Abril</h3><ul><li><span class="dia">13<small>seg</small></span><span class="desc">Nossa Senhora da Penha</span></li><li><span class="dia">20<small>seg</small></span><span class="desc"><span class="et pf">Ponto facultativo</span></span></li></ul></div></div></section>
Outros casos: `<span class="dia">1º a 6<small>qui a ter</small></span>` (período), `1º`, `20 a 31`; Corpus Christi: `...feriado)<br /><span class="et pf">Ponto facultativo</span>`; dia só da capital: `<span class="et vix">Só em Vitória</span>` → alcance "vitoria" (os outros "todos"). Pode haver a classe da section em outra ordem e quebras de linha entre as tags.
API: `pub fn ler_pagina(html: &str) -> Result<Vec<Dia>, String>`:
- cada section com data-ano vira os dias daquele ano; etiqueta "et pf" → Tipo::Facultativo, senão Tipo::Feriado; motivo = texto da descrição sem tags, entidades comuns decodificadas (&nbsp; &amp; &#8211; &aacute; e afins podem ficar de fora) e sem "|"; fonte = "TJES, " + o texto até a primeira vírgula do `p.fonte`.
- o recesso forense (descrição começa com "Recesso") fica de fora: o calendário já o trata.
- falha (Err em português) se não achar nenhuma section, se um ano tiver menos de 8 dias, se o mês for desconhecido, se uma data não existir ou se o dia da semana em <small> não bater com a data (protege contra erro do site; o período usa o primeiro e o último).
- mais `#[cfg(test)] mod tests` curto com um HTML pequeno (gerado por uma função do teste com 8+ dias válidos de 2026) e os erros de dia da semana trocado e de página sem section.
Funções de até 50 linhas, cada regex num OnceLock<Option<Regex>>.
