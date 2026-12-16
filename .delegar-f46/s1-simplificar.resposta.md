<!-- modelo: XiaomiMiMo/MiMo-V2.6-Pro[1m] -->
=== BUSCAR crates/zylos-ferramentas/src/patch.rs
 // Desfaz da última para a primeira, inclusive a que falhou (pode ter gravado em parte). let nao_voltaram: Vec<&str> = escritas[..=i] .iter() .rev() .filter(|(r, _)| { let volta = match originais.get(r).cloned().flatten() {  Some(t) => area.gravar(r, &t), None => area.apagar(r),  }; volta.is_err() }) .map(|(r, _)| r.as_str()) .collect();
=== TROCAR
 // Desfaz da última para a primeira, inclusive a que falhou (pode ter gravado em parte).
 let mut nao_voltaram: Vec<&str> = Vec::new();
 for (r, _) in escritas[..=i].iter().rev() { let voltou = match originais.get(r).cloned().flatten() { Some(t) => area.gravar(r, &t), None => area.apagar(r),
 }; if voltou.is_err() {  nao_voltaram.push(r.as_str());
 } }
=== FIM

=== BUSCAR crates/zylos-ferramentas/src/patch.rs json!({
 "type": "object",
 "properties": { "patch": { "type": "string", "minLength": 1,  "maxLength": 2_000_000,  "description": "O patch inteiro, de `*** Begin Patch` até `*** End Patch`." }
 }, "required": ["patch"],
 "additionalProperties": false }),
=== TROCAR json!({
 "type": "object", "properties": {
 "patch": {  "type": "string",  "minLength": 1,  "maxLength": 2_000_000, "description": "O patch inteiro, de `*** Begin Patch` até `*** End Patch`." }
 }, "required": ["patch"],   "additionalProperties": false }),
=== FIM

Bloco 1: no `aplicar_em`, troquei o `filter` com efeito colateral dentro do fechamento por um laço `for` explícito — desfazer escritas é um efeito, não um teste de filtro, e o laço deixa a ordem e a falha de cada passo claros, sem mudar comportamento.
Bloco 2: no `Default` de `AplicarPatch`, só corrigi a indentação do literal `json!`, que estava desalinhada em relação ao resto; conteúdo idêntico.

— XiaomiMiMo/MiMo-V2.6-Pro via GhostCLI · entrada 13032 / saída 2996 tokens
