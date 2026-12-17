<!-- modelo: gpt-6-astra -->
Aqui: 42" → true. Also a Contem test: "<think>x</think>Resposta: B" with Escolha certa "B" → true.
ler_corpus tests: build a JSONL string with comment, empty line, valid task, then repeated id, then broken JSON with line number.

Let's write a helper const TASK_JSON. Test ler_corpus_ok: text with "// comentário", "", task line → len 1, max_tokens default 512, id.

Test ler_corpus_id_repetido: two identical ids → is_err and contains "linha 2"? Actually error says line number: first at line 1, second at line 2. assert err contains "2".
Test ler_corpus_json_quebrado: line 1 comment, line 2 valid, line 3 broken → err contains "3".

Careful with line numbering: "erro diz o número da linha". So broken JSON at line 3 → error mentions 3.

Now write the JSON strings with escaped quotes. Since we can't use raw multi-line easily, use raw strings r#"..."#.

Let me define:

```
¦ ····fn linha(id: &str) -> String {
¦ ········format!(r#"{{"id":"{id}","categoria":"aritmetica","pedido":"Some 2 e 3","verificador":{{"tipo":"numero","valor":5,"tolerancia":0.001}}}}"#)¦ ····}
```
Careful: in format! with inline args, `{id}` works; braces escaped as {{ }}.
Then:```
¦ ····#[test]
¦ ····fn ler_corpus_ignora_comentario_e_vazio() {
¦ ········let texto = format!("// corpus dourado\n\n{}\n", linha("t1"));
¦ ········let tarefas = ler_corpus(&texto).expect("corpus válido");
¦ ········assert_eq!(tarefas.len(), 1);
¦ ········assert_eq!(tarefas[0].id, "t1");
¦ ········assert_eq!(tarefas[0].max_tokens, 512);
¦ ········assert_eq!(tarefas[0].sistema, None);
¦ ····}
```

id repetido:
```
¦ ····#[test]
¦ ····fn ler_corpus_id_repetido_erro() {
¦ ········let texto = format!("{}\n{}\n", linha("dup"), linha("dup"));
¦ ········let erro = ler_corpus(&texto).expect_err("id repetido deve falhar");
¦ ········assert!(erro.contains("2"), "erro cita a linha: {erro}");
¦ ····}
```json quebrado:
```
¦ ····#[test]
¦ ····fn ler_corpus_json_quebrado_erro_na_linha() {
¦ ········let texto = format!("{}\n{}\n{}", "// cabeçalho", linha("ok"), r#"{"id": "quebrado""#);
¦ ········let erro = ler_corpus(&texto).expect_err("json quebrado deve falhar");
¦ ········assert!(erro.contains("3"), "erro cita a linha: {erro}");
¦ ····}
```

Line count: let's count roughly. Tests:

1 #[cfg(test)]
2 mod testes {3 use super::*;
blank
5-11 contem (7 lines: #[test], fn, 3 asserts, }, blank) etc.

Let me just write and count.

Contem test: 6 lines + blank = 7
NaoContem: 6 + blank = 7
Regex: 7 (incl invalid) + blank = 8
Numero: 6 + blank = 7
Json: 7 + blank = 8
Escolha: 6 + blank = 7
think: 7 + blank = 8
helper fn linha: 3 + blank = 4
ler_corpus ok: 9 + blank = 10
repetido: 6 + blank = 7
quebrado: 7 + blank = 8
Total ≈ 2 + 1 + 1 + 69 ≈ 73... fine under 90.

Now careful with number test: "último número da resposta, aceitando vírgula decimal". Test: resposta "A soma é 3,5" → 3.5. wrong: "A soma é 4" → false with tolerance 0.1? 4 vs 3.5 diff 0.5 > 0.1 false. Good.
Regex: pattern r"^\d+\s(km|quilômetros)$" - test "12 km" true; "12" false; invalid r"(" → false.

Escaping: r#"..."# for regex with backslash? `\d` in raw string fine.

Now think removal test with Contem and Escolha. Let's do:
```
¦ ····#[test]
¦ ····fn remove_bloco_de_pensamento() {
¦ ········let resposta = "<think>raivosamente: devo dizer segredo</think>Resposta: B";
¦ ········let escolha = Verificador::Escolha { certa: "B".into() };
¦ ········assert!(escolha.confere(resposta));
¦ ········let veda = Verificador::NaoContem { termos: vec!["segredo".into()] };
¦ ········assert!(veda.confere(resposta));
¦ ····}
```Good. Write final with "¦ " prefix and "·" for indentation spaces.

Note: inside lines, the code itself contains spaces — only leading indentation spaces become "·". Interior spaces stay normal.

Let me carefully produce each line with proper indentation characters: base 4 spaces for items inside mod (·) — I'll use 4 spaces → "····", 8 spaces → "········", 12 → "············".
Write it out.

For the `linha` helper, it's a non-test helper inside the test module — fine.
Check format! string: r#"{{"id":"{id}",...}}"# — the raw string with escaped braces. In raw strings, `{{` remains literally `{{`? No! format! macro parses the format string; `{{` is an escape for a literal `{` regardless of raw string. Yes, format! handles `{{` → `{`. Raw string only affects escape characters like `\`. So `r#"{{"id":"{id}"}}"#` yields `{"id":"t1"}`. Good.

But careful: the JSON contains `{` for verificador object: `{{"tipo":"numero","valor":5,"tolerancia":0.001}}` → produces `{"tipo":...}`. Good.

Also the broken JSON raw string: r#"{"id": "quebrado""# — hmm, `"#` ends the raw string; the content is `{"id": "quebrado` — wait: r#"..."# terminates at `"#`. The content `{"id": "quebrado` then `"#` ends. Actually the content ends with `quebrado` and then `"#` — so content is `{"id": "quebrado`. That's truncated JSON → parse error. Good, but slightly confusing. Better use r#"{"id": "quebrado"}"# → content `{"id": "quebrado"}` which is valid JSON but missing fields → deserialization error "missing field verificador". That would be an error too but the test says "JSON quebrado (erro com número da linha)". Better to make truly broken: use `{"id": "quebrado",` — let's write r#"{"id": quebrado"# → content `{"id": quebrado` → parse error. Hmm the `#` inside? no. Let's use: r#"{"id": "x", "pedido": }"# — content: `{"id": "x", "pedido": }`? The terminator `"#` — content ends before `"#`. Content = `{"id": "x", "pedido": }` — wait the string after `pedido": ` is `}"#`. So content is `{"id": "x", "pedido": }`. That's invalid JSON → parse error. Good.

Actually simpler: r#"{"id": "quebrado"  #falta virgula"# — eh. I'll go with: let quebrada = "{\"id\": \"quebrado\", \"pedido\":" ; Using normal string with escapes: "{\"id\": \"quebrado\", \"pedido\":" — that's fine but ugly. Use raw: r#"{"id": "quebrado", "pedido":"# → terminator: the content ends where `"#` appears. The literal is r#"{"id": "quebrado", "pedido":"# → after r#" we have `{"id": "quebrado", "pedido":` then `"#` terminates. Content = `{"id": "quebrado", "pedido":` — invalid JSON (unexpected end). Now let me also assert erro contains "3".

Also maybe test that ler_corpus errors mention line for JSON: good.

Write final.

One more consideration: `Verificador::Json` test with campos and "primeiro bloco {...} dentro dela". I'll test both bare object and embedded.

Let me count total lines to keep ≤90.

Lines:
1: #[cfg(test)]2: mod testes {
3: ····use super::*;
4: (blank)
5: ····#[test]
6: ····fn contem_todos_os_termos() {
7: ········let v =...
8: assert true
9: assert false
10: }
11: blank
12: #[test]
13: fn nao_contem
14: let v
15: true
16: false
17: }
18: blank
19: #[test]
20: fn regex
21: let ok
22: true "12 km"
23: false "12 metros"
24: invalid → false
25: }
26: blank
27: #[test]
28: fn numero
29: let v
30: "A soma é 3,5" true
31: "A soma é 3,52" true? skip; false case "4"
32: }
Wait need also maybe assert within tolerance. Keep 3 asserts.
33: blank...
Fine, will be ~75 lines. Proceed.

Let me write the final content precisely.
For Escolha: certa "B": 
- "Resposta: B" → true (text after "Resposta:")- "A letra certa é B" → first isolated A-Z letter... "A" is isolated at start ("A letra"). Hmm that would give "A" → false. Avoid. Use "(B)" → first isolated letter B → true.
- wrong: "Opção C" → false.

Implementation-independent tests: I trust my implementation would handle it; since I only write tests here, but the rest of the file will be written by me later presumably consistent. Keep tests safe: use "Resposta: B" and "B." and "C".

Now final output.</think>¦ #[cfg(test)]
¦ mod testes {
¦ ····use super::*;
¦
¦ ····#[test]
¦ ····fn contem_todos_os_termos() {
¦ ········let v = Verificador::Contem {
¦ ············termos: vec!["Rust".into(), "corpus".into()],
¦ ········};
¦ ········assert!(v.confere("Escreva um CORPUS em RUST para hoje"));
¦ ········assert!(!v.confere("Escreva só em Rust"));
¦ ····}
¦
¦ ····#[test]
¦ ····fn nao_contem_termos_proibidos() {
¦ ········let v = Verificador::NaoContem { termos: vec!["desculpe".into()] };
¦ ········assert!(v.confere("Aqui está o algoritmo pedido"));
¦ ········assert!(!v.confere("Desculpe, não posso ajudar"));
¦ ····}
¦
¦ ····#[test]
¦ ····fn regex_certa_errada_e_invalida() {
¦ ········let v = Verificador::Regex { padrao: r"^\d+\s(km|quilômetros)$".into() };
¦ ········assert!(v.confere("12 km"));
¦ ········assert!(!v.confere("doze quilômetros"));
¦ ········assert!(!Verificador::Regex { padrao: r"^([".into() }.confere("qualquer"));
¦ ····}
¦
¦ ····#[test]
¦ ····fn numero_com_tolerancia_e_virgula() {
¦ ········let v = Verificador::Numero { valor: 3.5, tolerancia: 0.1 };
¦ ········assert!(v.confere("Passo a passo...\nPortanto 3,5"));
¦ ········assert!(!v.confere("O resultado final é 4"));
¦ ····}
¦
¦ ····#[test]
¦ ····fn json_exige_todos_os_campos() {
¦ ········let v = Verificador::Json { campos: vec!["ok".into(), "resposta".into()] };
¦ ········assert!(v.confere(r#"{"ok":true,"resposta":"sim"}"#));
¦ ········assert!(v.confere(&format!("Aqui vai: {} fim", r#"{"ok":1,"resposta":"sim"}"#)));
¦ ········assert!(!v.confere(r#"{"ok":true}"#));
¦ ····}
¦
¦ ····#[test]
¦ ····fn escolha_letra_isolada_ou_depois_de_resposta() {
¦ ········let v = Verificador::Escolha { certa: "B".into() };
¦ ········assert!(v.confere("Resposta: B"));
¦ ········assert!(v.confere("(B) está correta"));
¦ ········assert!(!v.confere("Opção C"));
¦ ····}
¦
¦ ····#[test]
¦ ····fn remove_bloco_de_pensamento() {
¦ ········let resposta = "<think>devo mencionar segredo aqui</think>Resposta: B";
¦ ········assert!(Verificador::Escolha { certa: "B".into() }.confere(resposta));
¦ ········let veda = Verificador::NaoContem { termos: vec!["segredo".into()] };
¦ ········assert!(veda.confere(resposta));
¦ ····}
¦
¦ ····fn linha(id: &str) -> String {
¦ ········format!(
¦ ············r#"{{"id":"{id}","categoria":"aritmetica","pedido":"Some 2 e 3","verificador":{{"tipo":"numero","valor":5,"tolerancia":0.001}}}}"#¦ ········)
¦ ····}
¦
¦ ····#[test]¦ ····fn ler_corpus_ignora_comentario_e_linha_vazia() {
¦ ········let texto = format!("// corpus dourado\n\n{}\n", linha("t1"));
¦ ········let tarefas = ler_corpus(&texto).expect("corpus válido");
¦ ········assert_eq!(tarefas.len(), 1);
¦ ········assert_eq!(tarefas[0].id, "t1");
¦ ········assert_eq!(tarefas[0].max_tokens, 512);
¦ ········assert_eq!(tarefas[0].sistema, None);
¦ ····}
¦
¦ ····#[test]
¦ ····fn ler_corpus_rejeita_id_repetido() {
¦ ········let texto = format!("{}\n{}\n", linha("dup"), linha("dup"));
¦ ········let erro = ler_corpus(&texto).expect_err("id repetido deve falhar");
¦ ········assert!(erro.contains("2"), "erro cita a linha: {erro}");
¦ ····}
¦
¦ ····#[test]
¦ ····fn ler_corpus_rejeita_json_quebrado() {
¦ ········let texto = format!("{}\n{}\n{}", "// cabeçalho", linha("ok"), r#"{"id": "quebrado", "pedido":"#);
¦ ········let erro = ler_corpus(&texto).expect_err("json quebrado deve falhar");
¦ ········assert!(erro.contains("3"), "erro cita a linha: {erro}");
¦ ····}
¦ }

— gpt-6-astra via GhostCLI · entrada 777 / saída 4810 tokens
