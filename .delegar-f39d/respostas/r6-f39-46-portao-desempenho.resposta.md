VEREDITO: reprovado

1. `estatistica.rs:2` — `use std::f64;` não usado. Correção: remova a linha.
2. `estatistica.rs:8` — `unwrap_or(Equal)` mascara NaN/inf que escapem de `limpar`. Correção: use `sort_by(|a,b| a.partial_cmp(b).unwrap())` após filtrar, ou `total_cmp`.
3. `estatistica.rs:50-51` — `mad_relativo` e `iqr_relativo` retornam `None` se mediana é 0.0, mas a spec exige `mad/mediana`. Correção: retorne `Some(m / med)` mesmo que resulte em infinito, ou documente o desvio.
4. `portao.rs:19` — Spec exige variantes `SemBaseline` e `ClasseDiferente{..}` no enum `Veredito`, mas foram implementadas como string em `erro_global`. Correção: adicione variantes ao enum ou crie `enum ErroGlobal { SemBaseline, ClasseDiferente { atual: String, base: String } }`.
5. `portao.rs:27-28` — `cfg!(target_os = "windows")` compila código Windows em build POSIX, gerando warning de env var inexistente e violando restrição do ambiente. Correção: use `#[cfg(target_os = "linux")]` e `#[cfg(not(...))]` em blocos separados.
6. `portao.rs:103` — `resumo_markdown` recebe `&BTreeSet<String>` fora da spec. Correção: mude assinatura para `pub fn resumo_markdown(&self) -> String` e itere sobre `self.resultados.keys()`.
7. `portao.rs:151-156` — Benchmarks novos (presentes em `atual` mas ausentes na baseline) são ignorados. A spec diz "bench que some do atual é falha", mas novos benches também deveriam ser julgados ou rejeitados por falta de baseline. Correção: itere sobre a união das chaves ou falhe explicitamente para novos benches.
8. `portao.rs:159-160` — `unwrap_or(0.0)` na mediana pode gerar falso positivo se todos os valores forem filtrados. Correção: trate `None` como erro ou falha de amostra.
9. `portao.rs:233` — Parse manual ignora argumentos desconhecidos (`_ => {}`). Correção: retorne `2` ao encontrar flag inválida.
10. `estatistica.rs` — Faltam testes unitários para `mad_relativo` e `iqr_relativo` com valores conhecidos exigidos pela spec.
11. `portao.rs` — Nenhum teste cobre a função `principal` nem a frase obrigatória de BM25 no markdown.