<!-- modelo: claude-opus-5-5 -->
` blocks.
- `fn ultimo_numero(texto: &str) -> Option<f64>` — last number, accepting comma decimal.
- `fn primeiro_bloco(texto: &str) -> Option<String>` — first `{...}` block (balanced braces, respecting strings ideally).
- `fn primeira_letra(texto: &str) -> Option<String>` — first isolated A-Z letter, or text after "Resposta:".

Let me write careful code.

sem_pensamento: iterate over occurrences of "<think>"... "</think>", remove those ranges; also handle unterminated `<think>` (remove to end). Return &str — tricky since we need to build; return String is simpler. Let's return String.

Actually let's do:

```rust
¦ fn sem_pensamento(texto: &str) -> String {
¦ let abre = "<think>";
¦ let fecha = "</think>";
¦ let mut saida = String::with_capacity(texto.len());
¦ let mut resto = texto;
¦ while let Some(i) = resto.find(abre) {
¦  ·saida.push_str(&resto[..i]);
¦  ·let depois = &resto[i + abre.len()..];¦ ·match depois.find(fecha) {
¦   ··Some(j) => resto = &depois[j + fecha.len()..],
¦   ··None => return saida,
¦  ·}
¦ }
¦  saida.push_str(resto);
¦ saida
¦ }
```

Hmm, nested match inside while with the braces. Fine.
ultimo_numero: scan with a manual approach: find digit runs with optional sign? Requirement: "último número da resposta, aceitando vírgula decimal '3,5'". Let's scan for sequences matching optional '-' and digits and one comma. Use char iteration:

```rust
¦ fn ultimo_numero(texto: &str) -> Option<f64> {
¦ let chars: Vec<char> = texto.chars().collect();
¦ let mut i = 0usize;
¦ let mut ultimo: Option<f64> = None;
¦  while i < chars.len() {
¦  ·let mut j = i;
¦ ·if chars[j] == '-' || chars[j] == '+' { j += 1; }
¦  ·let mut viu_digito = false;
¦ ·while j < chars.len() && chars[j].is_ascii_digit() { j += 1; viu_digito = true; }
¦   ·if !viu_digito { i += 1; continue; }
¦  ·let mut fim = j;
¦  ·if j < chars.len() && (chars[j] == ',' || chars[j] == '.') && j + 1 < chars.len() && chars[j+1].is_ascii_digit() {
¦  ··fim = j + 1;
¦ ··while fim < chars.len() && chars[fim].is_ascii_digit() { fim += 1; }
¦  ·}
¦  ·let trecho: String = chars[i..fim].iter().collect();
¦ ·let normal = trecho.replace(',', ".");
¦ ·if let Ok(n) = normal.parse::<f64>() { ultimo = Some(n); }
¦  ·i = fim;
¦ }
¦  ultimo¦ }
```

Note: "3,5" -> "3.5". Also careful: the comma check requires next char digit — good for lists like "1, 2, 3".

primeiro_bloco: find first '{', then scan tracking depth and strings with escapes; return the substring from '{' to matching '}' inclusive. If unbalanced, return None (or return to end? Better None). Let's do:

```rust
¦ fn primeiro_bloco(texto: &str) -> Option<String> {
¦ let bytes = texto.as_bytes();
¦ let inicio = texto.find('{')?;
¦  let mut profundidade = 0i32;
¦ let mut dentro_stringa = false;
¦ let mut escapado = false;
¦ for (i, c) in texto[inicio..].char_indices() {
¦  let i = inicio + i;
¦  let b = bytes[i];
¦  if dentro_stringa {
¦ ·if escapado { escapado = false; }
¦   ·else if b == b'\\' { escapado = true; }
¦ ·else if b == b'"' { dentro_stringa = false; }
¦   ·continue;¦ }
¦ ·match b {
¦ ·b'"' => dentro_stringa = true,
¦ ·b'{' => profundidade += 1,
¦ ·b'}' => {
¦  ·profundidade -= 1;
¦  ·if profundidade == 0 {
¦  ··return Some(texto[inicio..=i].to_string());
¦  ·}
¦  ·}
¦   ·_ => {}
¦ ·}
¦ }
¦ None
¦ }
```

Careful: `texto[inicio..].char_indices()` and byte index i valid. Good.

primeira_letra / resposta para Escolha: "a primeira letra A-Z isolada da resposta, ou o texto depois de 'Resposta:', é igual a `certa`". So a function `fn resposta_escolha(texto: &str) -> Option<String>`: if contains "Resposta:" (case-insensitive?) take text after it, else find first isolated letter A-Z (not adjacent to letters/digits/underscore). Return trimmed uppercase? Compare with certa — probably normalize to uppercase and compare. Let's return the extracted string trimmed; the confere will compare case-insensitively maybe. Spec: "é igual a `certa`". I'll normalize both to uppercase trimmed for robustness. Let's implement helper `fn letra_isolada(texto: &str) -> Option<char>` and `fn depois_de_resposta(texto: &str) -> Option<&str>`.

Let me keep it simple with two helpers:

```rust
¦ fn resposta_escolha(texto: &str) -> Option<String> {
¦ if let Some(pos) = achar_insensivel(texto, "resposta:") { ... }
```

Simpler: use `to_ascii_lowercase` scanning for "resposta:". Implement:
```rust
¦ fn texto_depois_de_resposta(texto: &str) -> Option<&str> {
¦ let baixo = texto.to_ascii_lowercase();
¦ let i = baixo.find("resposta:")?;
¦ Some(texto[i + "resposta:".len()..].trim())
¦ }```
Borrowing: `texto[i + 9..]` fine, returns &str tied to texto lifetime. Good.

```rust
¦ fn primeira_letra_isolada(texto: &str) -> Option<&str> {
¦ let bytes = texto.as_bytes();
¦  let mut inicio = None;
¦ for (i, b) in bytes.iter().enumerate() {
¦  if!b.is_ascii_alphabetic() { continue; }¦   let isolada_a_esq = i == 0 || !(bytes[i-1].is_ascii_alphanumeric() || bytes[i-1] == b'_');
¦  let isolada_a_dir = i + 1 >= bytes.len() ||!(bytes[i+1].is_ascii_alphanumeric() || bytes[i+1] == b'_');
¦ if isolada_a_esq && isolada_a_dir { inicio = Some(i); break; }
¦ }
¦ let i = inicio?;
¦  Some(&texto[i..i+1])
¦ }
```
Careful with UTF-8: bytes iter gives byte values; ascii alphabetic only true for ASCII letters; slicing at ASCII byte boundary is safe since we only slice at positions where byte is ASCII letter. But the loop uses bytes which could be part of multibyte chars — is_ascii_alphanumeric() would be false for bytes >= 0x80, fine.

Now confere:

```rust
¦ impl Verificador {
¦ pub fn confere(&self, resposta: &str) -> bool {
¦ let limpo = sem_pensamento(resposta);
¦  let limpo = limpo.trim();
¦ match self {
¦   Verificador::Contem { termos } => {
¦ let baixo = limpo.to_lowercase();
¦  !termos.is_empty() && termos.iter().all(|t| {
¦  let t = t.trim().to_lowercase();¦  !t.is_empty() && baixo.contains(&t)
¦  })
¦ }
¦    Verificador::NaoContem { termos } => {
¦ let baixo = limpo.to_lowercase();
¦  termos.iter().all(|t| !baixo.contains(&t.trim().to_lowercase()))
¦ }
¦  Verificador::Regex { padrao } => {
¦   match Regex::new(padrao) { Ok(r) => r.is_match(limpo), Err(_) => false }
¦ }
¦  Verificador::Numero { valor, tolerancia } => match ultimo_numero(limpo) {
¦   Some(n) => (n - valor).abs() <= tolerancia.abs(),
¦  None => false,
¦ },
¦ Verificador::Json { campos } => match primeiro_bloco(limpo) {
¦  Some(bloco) => match serde_json::from_str::<serde_json::Value>(&bloco) {
¦   Ok(v) => {
¦    match v {... }
¦  }
¦ Err(_) => false,
¦ },
¦ None => false,
¦ },
¦  Verificador::Escolha { certa } => { ... }¦ }
¦ }
¦ }
```

For Json: check object with all campos. If limpo itself is JSON object, use it directly; else first block. Let's do: try parse whole limpo; if fails, try primeiro_bloco. Then check it's an object and contains all campos (and campos non-empty? require non-empty maybe). I'll require `!campos.is_empty()`? Hmm, a verifier with zero fields would trivially pass. Keep requiring campos non-empty for robustness? Spec doesn't say. I'll allow but require object. Actually safer: require all campos present and campos not empty. I'll just require presence; but tests I write... tests aren't in this part. I'll require `!campos.is_empty()` — no, that could surprise. Let me just check all campos present and object type. Fine.
Check field presence: `v.get(campo).map(|x| !x.is_null()).unwrap_or(false)` — I'd say field present (even null counts? maybe require non-null). Keep: field exists and not null.

For Escolha: get candidate: text after "Resposta:" if present else first isolated letter. Compare uppercase trimmed with certa uppercase trimmed.Let's write:
```rust
¦  Verificador::Escolha { certa } => {
¦ let certa = certa.trim().to_uppercase();
¦ if certa.is_empty() { return false; }
¦  match texto_depois_de_resposta(limpo) {
¦   Some(t) if !t.is_empty() => t.to_uppercase() == certa,
¦  Some(_) => false,
¦  None => match primeira_letra_isolada(limpo) {
¦   Some(l) => l.to_uppercase() == certa,
¦  None => false,
¦   },
¦  }
¦   }
```

Hmm if certa is multi-char like "B" fine. If "Resposta: B" then t = "B" → matches. Good.

Wait: certa could be full text? Spec says certa is a letter presumably. Fine.

Regex: need `regex::Regex` path — no `use` at top allowed in this part, so use full path `regex::Regex::new(...)`. That's allowed since regex is a dependency.

serde_json full path used above. Good.

Now the number of lines ~ under 90. Let's count roughly. It'll be around 95 maybe. Let me trim.

Let me finalize and format each line with "¦ " prefix and indentation as "·" per level (each indent space becomes "·"). I'll use 4-space indent → 4 "·"? The rule: "Cada espaço de recuo no começo da linha vira '·' (ponto médio)". So indentation of 4 spaces → "····". That's heavy but let's follow. Hmm, that makes lines long. Maybe use 2-space indentation to be more compact? I'll use 4 spaces standard but that means 4 middots. To keep readable and within limits, I'll use 4 spaces → "····". Actually let me use 2-space indents to reduce clutter? Rust convention 4. I'll use 4 and accept.

Hmm, careful: after "¦ " prefix, then middots for indentation, then code. Line empty = just "¦".

Let me count lines:
1 sem_pensamento fn: ~14 lines + blank
2 ultimo_numero: ~223 primeiro_bloco: ~28 — that's a lot. Total ~90+ already exceeds. Need to compress.
Let me compress primeiro_bloco using a simpler approach without string-awareness? Risk: `{` inside string. Keep simple but compact:

```rust
¦ fn primeiro_bloco(texto: &str) -> Option<&str> {
¦ let inicio = texto.find('{')?;
¦ let bytes = texto.as_bytes();
¦ let mut fundo = 0i32;
¦ let mut stringa = false;
¦ let mut escapado = false;
¦ for (i, b) in bytes.iter().enumerate().skip(inicio) {
¦ ·if stringa {
¦  ··if escapado { escapado = false } else if *b == b'\\' { escapado = true } else if *b == b'"' { stringa = false }
¦  ··continue
¦  ·}
¦ ·match *b {
¦  ··b'"' => stringa = true,
¦  ··b'{' => fundo += 1,
¦     ··b'}' if fundo > 0 => {
¦  ··fundo -= 1;
¦ ··if fundo == 0 { return Some(&texto[inicio..=i]) }
¦  ·},
¦   ··_ => {}
¦ ·}
¦ }
¦ None
¦ }
```
Careful with `b'}' if fundo > 0` — when fundo == 0 at start? inicio is a '{' so fundo >= 1 inside. Actually after finding '{' at inicio, the loop starts at inicio with '{' → fundo=1. So the guard `fundo > 0` handles stray. Ok. But a stray `}` before any `{`? Loop starts at '{' so fine.

Return &str (borrowed from texto). Good — then `from_str` on &str.

Note: `texto[inicio..=i]` — i is byte index of '}' which is ASCII, valid boundary. Good.

Now count:
- sem_pensamento: 13 lines
- ultimo_numero: ~20
- primeiro_bloco: ~22
- texto_depois_de_resposta: 5
- primeira_letra_isolada: ~14
- confere: ~35

Total ≈ 109 + blanks. Over 90. Need trimming. The prompt says max ~90 lines. Let me compress harder.

Compress sem_pensamento:
```rust
¦ fn sem_pensamento(texto: &str) -> String {
¦ let mut saida = String::with_capacity(texto.len());
¦ let mut resto = texto;
¦ while let Some(i) = resto.find("<think>") {
¦  ·saida.push_str(&resto[..i]);
¦  ·let r = &resto[i + 7..];
¦ ·match r.find("</think>") {
¦  ··Some(j) => resto = &r[j + 8..],
¦ ··None => return saida,
¦  ·}
¦ }
¦  saida.push_str(resto);
¦ saida
¦ }```
13 lines. "<think>" len = 7, "</think>" len = 8. Correct.

Compress ultimo_numero:
```rust
¦ fn ultimo_numero(texto: &str) -> Option<f64> {
¦ let c: Vec<char> = texto.chars().collect();
¦ let mut i = 0;
¦ let mut ultimo = None;
¦ while i < c.len() {
¦ ·if !(c[i].is_ascii_digit() || ((c[i] == '-' || c[i] == '+') && i + 1 < c.len() && c[i + 1].is_ascii_digit())) { i += 1; continue }
¦ ·let mut j = i + (c[i]!= '-' && c[i] != '+') as usize; // hmm
```
Simpler: build trecho char by char:
```rust
¦  ·let mut j = i;
¦  ·if c[j] == '-' || c[j] == '+' { j += 1 }
¦  ·while j < c.len() && c[j].is_ascii_digit() { j += 1 }
¦  ·if j < c.len() && c[j] == ',' && j + 1 < c.len() && c[j + 1].is_ascii_digit() {
¦ ·j += 1;
¦  ·while j < c.len() && c[j].is_ascii_digit() { j += 1 }
¦  ·}
¦  ·let trecho: String = c[i..j].iter().collect();
¦ ·if let Ok(n) = trecho.replace(',', ".").parse::<f64>() { ultimo = Some(n) }
¦  ·i = j.max(i + 1);
¦ }
¦  ultimo
¦ }
```
Wait: the while loop start check must ensure at least one digit. If chars[i] is '-' and next is digit, ok. Let me set the guard at top: only start a scan if there's a digit following optionally a sign. Implement:```rust
¦  ·let mut k = i;
¦  ·if c[k] == '-' || c[k] == '+' { k += 1 }
¦  ·if k >= c.len() || !c[k].is_ascii_digit() { i += 1; continue }
```
That's 4 extra lines. Alternatively simpler: drop sign handling entirely (numbers with negative sign? possible "temperatura -3,5"). Keep sign but compact:

```rust
¦ fn ultimo_numero(texto: &str) -> Option<f64> {
¦ let c: Vec<char> = texto.chars().collect();
¦ let mut i = 0;
¦ let mut ultimo = None;
¦ while i < c.len() {
¦ ·let mut k = i;
¦  ·if c[k] == '-' || c[k] == '+' { k += 1 }
¦  ·if k >= c.len() || !c[k].is_ascii_digit() { i += 1; continue }
¦ ·let mut j = k;
¦  ·while j < c.len() && c[j].is_ascii_digit() { j += 1 }
¦   ·if c.get(j) == Some(&',') && c.get(j + 1).map_or(false, char::is_ascii_digit) {
¦ ·j += 1;
¦  ·while j < c.len() && c[j].is_ascii_digit() { j += 1 }
¦ ·}
¦ ·let trecho: String = c[i..j].iter().collect();
¦ ·if let Ok(n) = trecho.replace(',', ".").parse::<f64>() { ultimo = Some(n) }
¦ ·i = j;
¦  }
¦ ultimo
¦ }
```
`c.get(j) == Some(&',')` works (&char compare). `c.get(j+1).map_or(false, char::is_ascii_digit)` — map_or on Option<&char> needs closure char::is_ascii_digit taking &char? `char::is_ascii_digit` has signature fn(&char)? No: `pub fn is_ascii_digit(&self) -> bool` — it's `fn(&char) -> bool`? For primitive char methods defined via impl char, `char::is_ascii_digit` as a path has type `fn(&char) -> bool`. Yes, `char::is_ascii_digit(&self)` → `fn(&char) -> bool`. map_or(false, f) with f: FnOnce(&char)->bool. Works.

Hmm but `i = j` — since we guaranteed at least one digit, j > i, no infinite loop. Good. Line count: 20 lines. Slightly trim by combining the two digit loops? Not easily. 20 is ok-ish.

Actually I could simplify: use a manual scan without Vec<char> by using byte indexing on the &str? Chars needed for digits. Keep.

Compress primeira_letra_isolada + texto_depois_de_resposta into confere? Could inline but keep helpers small.

```rust
¦ fn letra_isolada(texto: &str) -> Option<char> {
¦ let c = texto.chars().collect::<Vec<_>>();¦ for (i, &ch) in c.iter().enumerate() {
¦ if !ch.is_ascii_alphabetic() { continue }
¦ ·let antes = i.checked_sub(1).map(|k| c[k]).unwrap_or(' ');
¦  ·let depois = c.get(i + 1).copied().unwrap_or(' ');
¦  ·let fronteira = |x: char| x.is_alphanumeric() || x == '_';
¦ ·if !fronteira(antes) && !fronteira(deposio) { return Some(ch) }
¦  }
¦ None
¦ }
```
11 lines. Careful with closure defined in loop — fine.

texto_depois_de_resposta: ```rust
¦ fn texto_apos_resposta(texto: &str) -> Option<&str> {
¦ let baixo = texto.to_ascii_lowercase();
¦ baixo.find("resposta:").map(|i| texto[i + 9..].trim())
¦ }
```
4 lines. Note `i+9` byte index valid since ASCII search. Good.

Now confere, compress:

```rust
¦ impl Verificador {
¦ pub fn confere(&self, resposta: &str) -> bool {
¦ let texto = sem_pensamento(resposta);
¦ let texto = texto.trim();
¦ match self {
¦   Verificador::Contem { termos } => {
¦ let baixo = texto.to_lowercase();
¦  !termos.is_empty()
¦  && termos.iter().all(|t| baixo.contains(&t.trim().to_lowercase()))
¦ }
¦    Verificador::NaoContem { termos } => {
¦ let baixo = texto.to_lowercase();
¦   termos.iter().all(|t| !baixo.contains(&t.trim().to_lowercase()))
¦ }
¦  Verificador::Regex { padrao } => match regex::Regex::new(padrao) {
¦   Ok(r) => r.is_match(texto),
¦ Err(_) => false,
¦ },
¦  Verificador::Numero { valor, tolerancia } => ultimo_numero(texto)
¦   .map_or(false, |n| (n - valor).abs() <= tolerancia.abs()),
¦   Verificador::Json { campos } => {
¦ let bruto = serde_json::from_str::<serde_json::Value>(texto)
¦   .or_else(|_| primeiro_bloco(texto).map(String::from))
¦    ...
```
Hmm primeiro_bloco returns &str now. Let's make primeiro_bloco return Option<&str> and then:
```rust
¦  Verificador::Json { campos } => match serde_json::from_str::<serde_json::Value>(texto)
¦  .or_else(|_| primeiro_bloco(texto).map(serde_json::from_str))
¦ {
¦  Ok(serde_json::Value::Object(obj)) => campos.iter().all(|k| {
¦   obj.get(k.as_str()).map_or(false, |v| !v.is_null())¦ }),
¦  _ => false,
¦  }
```
`or_else(|_| primeiro_bloco(texto).map(serde_json::from_str))` — the closure returns Result<Value, Error> since map on Option<&str> gives Result<Value, _>. Type inference: first from_str::<Value> gives Result<Value, serde_json::Error>; or_else closure must return Result<Value, serde_json::Error> — `primeiro_bloco(texto).map(serde_json::from_str)` infers same type from context. Should be fine since or_else's F: FnOnce(E) -> Result<U, F::Error> where F::Error = serde_json::Error... Actually signature: `fn or_else<F, O, E>(self, op: F) -> Result<T, E> where F: FnOnce(E) -> Result<T, E>`. So both are same error type, unification works. Good.

Note `serde_json::from_str` as function path with &str arg: `primeiro_bloco(texto)` is Option<&str>, `.map(serde_json::from_str)` — needs `serde_json::from_str::<serde_json::Value>` inference from Result<T,E> where T = Value. Should work.
Hmm but if texto itself is not JSON and there's a block, we parse the block. If texto is a bare JSON object it parses directly. Good. But note: if texto parses directly but is an array, we get `_ => false`. Fine.

Escolha:
```rust
¦  Verificador::Escolha { certa } => {
¦ let certa = certa.trim().to_uppercase();¦ match texto_apos_resposta(texto) {
¦   Some(t) if !t.is_empty() => t.to_uppercase() == certa,
¦  Some(_) => false,
¦  None => letra_isolada(texto).map_or(false, |l| l.to_uppercase() == certa),
¦  }
¦   }¦ }
¦ }
¦ }
```
Total count: 13 + 20 + ~20 + 11 + 4 + ~28 = ~96 plus blank lines. Slightly over ~90. Acceptable-ish ("no máximo ~170 linhas no total", this part "~90"). Let me trim a bit: compress primeiro_bloco's string handling into one long line (already). Let me count primeiro_bloco exactly:

1 fn primeiro_bloco(texto: &str) -> Option<&str> {
2 let inicio = texto.find('{')?;
3 let bytes = texto.as_bytes();
4 let mut fundo = 0i32;
5 let mut stringa = false;
6 let mut escapado = false;
7 for (i, b) in bytes.iter().enumerate().skip(inicio) {
8 ·if stringa { ... ; continue }
9 ·}10 ·match *b {
11 ··b'"' => stringa = true,
12 ··b'{' => fundo += 1,
13 ··b'}' if fundo > 0 => {
14 ··fundo -= 1;
15 ··if fundo == 0 { return Some(&texto[inicio..=i]) }
16 ··}
17 ··_ => {}
18 ·}
19 }
20 None
21 }

That's 21. Hmm. Could reduce: skip `stringa`/`escapado` handling? Requirement mentions "primeiro bloco {...}" — brace matching. Keeping string awareness is nicer. Alternatively, a simpler robust approach: scan for balanced braces ignoring strings but... I'll keep. Maybe I can merge declarations: `let mut fundo = 0i32; let mut stringa = false; let mut escapado = false;` onto fewer lines? Rust allows `let mut a = 0; let mut b = false;` on one line. I could write:

```
¦  let mut fundo = 0i32;
¦ let mut estado = (false, false); // hmm worse
```
Better: combine into two lines:
```
¦ let mut fundo = 0i32;
¦ let mut stringa = false;
¦ let mut escapado = false;
```→ `let mut fundo = 0i32; let mut stringa = false; let mut escapado = false;` one line. That saves 2. Acceptable style-wise? Slightly unusual but fine. I'd rather keep readable. I'll keep 3 lines but shorten elsewhere.

Overall ~95-100 lines including blanks. The instruction "No máximo ~90 linhas" — approximately. I'll aim to be near 90. Let me merge some.

Final formatting with middots. Use 4-space indentation → "····". For nested inside match arms inside impl, that'd be 12+ middots... e.g. inside `match self {` (4) → arm at 8 → arm body at 12. Lines with 12 middots. Long but ok. Maybe use 2-space indentation to keep lines shorter and reduce total? The rule says each indentation space becomes "·". I'll use 4 spaces consistently (Rust fmt style). Hmm, that's a lot of middots for deep nesting. I'll reduce nesting in confere by extracting arms to helper-ish? It's fine.

Actually, to keep lines readable, I'll use 4-space indent but structure arms compactly.

Let me write final answer.

One more: the `Contem` arm with `!termos.is_empty()` — fine.
Write it out with proper prefix. Also comments in Portuguese, minimal.

Double-check `letra_isolada` typo fix.

Also `texto_apos_resposta`: `baixo.find("resposta:")` — if found at index i, `texto[i + 9..]`. "resposta:" has length 9. Good.

Edge: choice answer might be "Resposta: B) algo" — t = "B) algo" → to_uppercase!= "B". Maybe better to take first isolated letter after "Resposta:" too. Improve: after "Resposta:", if the trimmed remainder equals certa or its first letter matches? Spec: "o texto depois de 'Resposta:' é igual a certa". Keep strict but fall back: I'll do: `let t = ...; t.to_uppercase() == certa` strict. Fine as spec'd.
Let me finalize code.

Final check on confere Regex: pattern with regex crate; `r.is_match(texto)`.

Write answer now.</think>¦ impl Verificador {
¦ /// Confere a resposta de um modelo, ignorando blocos de raciocínio `<think>`.
¦ pub fn confere(&self, resposta: &str) -> bool {
¦ let limpo = sem_pensamento(resposta);
¦ let limpo = limpo.trim();
¦ match self {
¦  Verificador::Contem { termos } => {
¦  let baixo = limpo.to_lowercase();
¦  !termos.is_empty()
¦  && termos.iter().all(|t| baixo.contains(&t.trim().to_lowercase()))
¦ }
¦  Verificador::NaoContem { termos } => {
¦ let baixo = limpo.to_lowercase();
¦  termos.iter().all(|t| !baixo.contains(&t.trim().to_lowercase()))
¦ }
¦  Verificador::Regex { padrao } => match regex::Regex::new(padrao) {
¦  Ok(re) => re.is_match(limpo),
¦ Err(_) => false,
¦ },
¦ Verificador::Numero { valor, tolerancia } => ultimo_numero(limpo)
¦   .map_or(false, |n| (n - valor).abs() <= tolerancia.abs()),
¦  Verificador::Json { campos } => match serde_json::from_str::<serde_json::Value>(limpo)
¦   .or_else(|_| primeiro_bloco(limpo).map(serde_json::from_str))
¦ {
¦  Ok(serde_json::Value::Object(obj)) => campos.iter().all(|campo| {
¦  obj.get(campo.as_str()).map_or(false, |v|!v.is_null())¦ }),
¦ _ => false,
¦ },
¦  Verificador::Escolha { certa } => {
¦ let certa = certa.trim().to_uppercase();
¦ match texto_apos_resposta(limpo) {
¦  Some(t) if!t.is_empty() => t.to_uppercase() == certa,
¦ Some(_) => false,
¦  None => letra_isolada(limpo).map_or(false, |l| l.to_uppercase() == certa),
¦ }
¦    }
¦ }
¦  }
¦ }
¦
¦ /// Remove trechos `<think>...</think>` (e um `<think>` não fechado) da resposta.
¦ fn sem_pensamento(texto: &str) -> String {
¦ let mut saida = String::with_capacity(texto.len());
¦ let mut resto = texto;
¦ while let Some(i) = resto.find("<think>") {
¦  saida.push_str(&resto[..i]);
¦  let r = &resto[i + 7..];
¦  match r.find("</think>") {
¦  Some(j) => resto = &r[j + 8..],
¦  None => return saida,
¦  }
¦ }
¦  saida.push_str(resto);
¦ saida
¦ }
¦
¦ /// Último número da resposta, aceitando vírgula decimal ("3,5").
¦ fn ultimo_numero(texto: &str) -> Option<f64> {
¦ let c: Vec<char> = texto.chars().collect();
¦ let mut ultimo = None;
¦ let mut i = 0;
¦ while i < c.len() {
¦  let mut k = i;
¦ if c[k] == '-' || c[k] == '+' {
¦  k += 1;
¦ }
¦ if k >= c.len() || !c[k].is_ascii_digit() {
¦ i += 1;
¦ continue;
¦ }
¦  let mut j = k;
¦  while j < c.len() && c[j].is_ascii_digit() {¦ j += 1;
¦ }
¦  if c.get(j) == Some(&',') && c.get(j + 1).map_or(false, char::is_ascii_digit) {
¦ j += 1;
¦  while j < c.len() && c[j].is_ascii_digit() {
¦ j += 1;
¦  }
¦ }
¦  let trecho: String = c[i..j].iter().collect();
¦ if let Ok(n) = trecho.replace(',', ".").parse::<f64>() {
¦   ultimo = Some(n);
¦   }
¦ i = j;
¦ }
¦ ultimo
¦ }
¦
¦ /// Primeiro bloco `{...}` balanceado da resposta (respeitando aspas e escapes).
¦ fn primeiro_bloco(texto: &str) -> Option<&str> {
¦ let inicio = texto.find('{')?;¦ let bytes = texto.as_bytes();¦ let mut fundo = 0i32;
¦ let mut stringa = false;
¦ let mut escapado = false;
¦ for (i, b) in bytes.iter().enumerate().skip(inicio) {
¦ if stringa {
¦ if escapado {
¦   escapado = false;
¦   } else if *b == b'\\' {
¦   escapado = true;
¦   } else if *b == b'"' {
¦   stringa = false;
¦  }
¦  continue;
¦ }
¦ match *b {
¦ b'"' => stringa = true,
¦  b'{' => fundo += 1,
¦  b'}' if fundo > 0 => {
¦  fundo -= 1;
¦  if fundo == 0 {
¦  return Some(&texto[inicio..=i]);
¦ }
¦  }¦  _ => {}
¦   }
¦  }
¦ None
¦ }
¦
¦ /// Texto depois de "Resposta:", se houver (busca sem diferenciar maiúsculas).
¦ fn texto_apos_resposta(texto: &str) -> Option<&str> {
¦ let baixo = texto.to_ascii_lowercase();
¦  baixo.find("resposta:").map(|i| texto[i + 9..].trim())
¦ }
¦
¦ /// Primeira letra A-Z isolada (não colada a letras, dígitos ou `_`).
¦ fn letra_isolada(texto: &str) -> Option<char> {
¦ let c: Vec<char> = texto.chars().collect();¦ let fronteira = |x: char| x.is_alphanumeric() || x == '_';
¦ for (i, &ch) in c.iter().enumerate() {
¦  if !ch.is_ascii_alphabetic() {
¦   continue;
¦ }
¦ let antes = i.checked_sub(1).and_then(|k| c.get(k)).copied().unwrap_or(' ');
¦  let depois = c.get(i + 1).copied().unwrap_or(' ');
¦ if !fronteira(antes) &&!fronteira(depois) {
¦  return Some(ch);
¦  }
¦ }
¦ None
¦ }

— claude-opus-5-5 via GhostCLI · entrada 811 / saída 8678 tokens
