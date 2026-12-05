Você é revisor de código Rust do projeto zylos-next (agente de IA em Rust). Um OUTRO modelo escreveu a mudança (diff) abaixo a partir da especificação abaixo. Revise em duas etapas, nesta ordem:

1. Conformidade com a especificação: liste cada requisito da especificação e diga se o código cumpre (SIM/NÃO/PARCIAL), citando a função. Requisito faltando ou diferente é problema.
2. Qualidade: bugs (off-by-one, pânico possível, overflow, fatias de string em byte que não é limite de char, laços infinitos, divisão por zero), testes que não testam o que dizem, código que não compila com rustc estável ou que falha no `cargo clippy -- -D warnings`, desempenho ruim óbvio.

Formato da resposta:
- Primeira linha exatamente: `VEREDITO: APROVADO` ou `VEREDITO: CORRIGIR`.
- Depois a lista de conformidade (curta).
- Depois os problemas, numerados, cada um com: gravidade (alta/média/baixa), onde (função), o que está errado, e a correção exata (trecho de código substituto).
Não reescreva o arquivo inteiro. Não invente problemas: se estiver bom, aprove.

## Especificação
# Tarefa T9b (F39.18, ligação 2 de 3): poda e compactação arquivam o texto inteiro

Hoje, quando o contexto enche, a poda (`podar_resultados_velhos`) corta resultados velhos deixando os primeiros 600 caracteres, e a compactação (`compactar_ate`) troca o resultado por `COMPACTADO` (guarda no máximo 4000 caracteres na memória do bot). O texto inteiro some da conversa. A execução agora tem `e.arquivo_contexto: ArquivoContexto` (módulo `crate::arquivo_contexto`, já importável como `arquivo_contexto::...` em lib.rs), com:
```rust
impl ArquivoContexto {
    pub fn arquivar(&mut self, id_chamada: &str, ferramenta: &str, texto: &str, motivo: &str) -> String; // chave; idempotente
    pub fn marcador(a: &Arquivado) -> String; // "[arquivado chave=K linhas=N ferramenta=F: use contexto.recuperar_faixa para ler]"
    pub itens: Vec<Arquivado>, // Arquivado { chave, id_chamada, ferramenta, texto, linhas, motivo }
}
```
Faça:
1. Uma função livre nova em lib.rs (perto de `tirar_raciocinio`): `fn nome_da_ferramenta(mensagens: &[Mensagem], id_chamada: &str) -> String` que procura nas `Mensagem::Assistente { chamadas, .. }` a chamada com `id == id_chamada` e devolve o `nome` (ou `"?"`).
2. Uma função livre `fn arquivar_texto(e: &mut Execucao, id_chamada: &str, texto: &str, motivo: &str) -> String` que arquiva em `e.arquivo_contexto` e devolve o marcador do item arquivado (procure o item pela chave devolvida; se não achar, devolva string vazia).
3. Em `podar_resultados_velhos`: para cada resultado podado, arquive o texto INTEIRO (motivo "poda") e ponha o marcador no fim do texto podado, no lugar de "o conteúdo inteiro está no rastro da execução" quando não guardou na memória (quando guardou na memória, acrescente o marcador depois do aviso da memória). O texto podado continua contendo `PODADO` (outras partes do código dependem disso).
4. Em `compactar_ate`: guarde também o `id_chamada` de cada resultado que sai; arquive o texto INTEIRO de cada parte de texto (motivo = o `motivo` recebido); troque `*partes = vec![Parte::texto(COMPACTADO)]` por `Parte::texto(format!("{COMPACTADO} {marcador}"))`. A detecção de "já compactado" passa de `texto == COMPACTADO` para `texto.starts_with(COMPACTADO)`, e em `podar_resultados_velhos` o teste `texto != COMPACTADO` vira `!texto.starts_with(COMPACTADO)`. Atenção ao empréstimo: `e.mensagens[i]` está emprestado mutável no laço; colete (id, textos) primeiro, solte o empréstimo, arquive, e depois troque as partes.
5. Um teste de unidade novo no `mod testes` de lib.rs NÃO é necessário (o laço tem testes de integração); só garanta que compila.

Código atual:

## Resultado: compila, clippy limpo, cargo test -p zylos-agente (todos os testes, inclusive os do laço) passam. O rascunho do GPTAstra veio com uma linha perdida no transporte e um bug: a compactação adiava a troca das partes, então tokens_estimados(e) não caía dentro do laço e compactava tudo; o coordenador montou a mudança trocando cada resultado na hora, como antes. Revise o diff final.

## Diff
```diff
diff --git a/crates/zylos-agente/src/lib.rs b/crates/zylos-agente/src/lib.rs
index 128f02a..e1739ee 100644
--- a/crates/zylos-agente/src/lib.rs
+++ b/crates/zylos-agente/src/lib.rs
@@ -2936,7 +2936,7 @@ impl Agente {
                 if let [Parte::Texto { texto }] = partes.as_slice() {
                     if texto.chars().count() > PODA_ACIMA_DE
                         && !texto.contains(PODADO)
-                        && texto != COMPACTADO
+                        && !texto.starts_with(COMPACTADO)
                         && !texto.starts_with(RESUMIDO)
                     {
                         podar.push((i, texto.clone()));
@@ -2950,16 +2950,22 @@ impl Agente {
         let textos: Vec<String> = podar.iter().map(|(_, t)| t.clone()).collect();
         let guardou = self.guardar_na_memoria(e, &textos).await;
         let onde = if guardou {
-            "o conteúdo foi guardado na memória (use memoria.buscar)"
+            "o conteúdo foi guardado na memória (use memoria.buscar); "
         } else {
-            "o conteúdo inteiro está no rastro da execução"
+            ""
         };
         for (i, t) in &podar {
+            let id = match &e.mensagens[*i] {
+                Mensagem::ResultadoFerramenta { id_chamada, .. } => id_chamada.clone(),
+                _ => String::new(),
+            };
+            // F39.18: o texto inteiro fica no arquivo da execução, recuperável por faixa.
+            let marcador = arquivar_texto(e, &id, t, "poda");
             let total = t.chars().count();
             let comeco: String = t.chars().take(PODA_MANTEM).collect();
             if let Mensagem::ResultadoFerramenta { partes, .. } = &mut e.mensagens[*i] {
                 *partes = vec![Parte::texto(format!(
-                    "{comeco}\n[... {} {PODADO}; {onde}]",
+                    "{comeco}\n[... {} {PODADO}; {onde}{marcador}]",
                     total.saturating_sub(PODA_MANTEM)
                 ))];
             }
@@ -3101,21 +3107,34 @@ impl Agente {
             if tokens_estimados(e) <= alvo {
                 break;
             }
-            if let Mensagem::ResultadoFerramenta { partes, .. } = &mut e.mensagens[i] {
-                let ja = matches!(partes.as_slice(), [Parte::Texto { texto }]
-                    if texto == COMPACTADO || texto.starts_with(RESUMIDO));
-                if !ja {
+            let (id, inteiro) = match &e.mensagens[i] {
+                Mensagem::ResultadoFerramenta {
+                    partes, id_chamada, ..
+                } => {
+                    let ja = matches!(partes.as_slice(), [Parte::Texto { texto }]
+                        if texto.starts_with(COMPACTADO) || texto.starts_with(RESUMIDO));
+                    if ja {
+                        continue;
+                    }
+                    let mut inteiro: Vec<&str> = Vec::new();
                     for p in partes.iter() {
                         if let Parte::Texto { texto } = p {
                             textos.push(texto.chars().take(4_000).collect());
+                            inteiro.push(texto);
                         }
                     }
-                    *partes = vec![Parte::texto(COMPACTADO)];
-                    primeiro.get_or_insert(i);
-                    removidos += 1;
-                    // F37.2: instruções que vinham nesses resultados voltam no próximo toque.
-                    e.instrucoes_tocadas.clear();
+                    (id_chamada.clone(), inteiro.join("\n"))
                 }
+                _ => continue,
+            };
+            // F39.18: o texto inteiro fica no arquivo da execução, recuperável por faixa.
+            let marcador = arquivar_texto(e, &id, &inteiro, motivo);
+            if let Mensagem::ResultadoFerramenta { partes, .. } = &mut e.mensagens[i] {
+                *partes = vec![Parte::texto(format!("{COMPACTADO} {marcador}"))];
+                primeiro.get_or_insert(i);
+                removidos += 1;
+                // F37.2: instruções que vinham nesses resultados voltam no próximo toque.
+                e.instrucoes_tocadas.clear();
             }
         }
         let mut resumiu = false;
@@ -3170,6 +3189,32 @@ fn tirar_raciocinio(e: &mut Execucao) {
 }
 
 const COMPACTADO: &str = "[resultado antigo removido para caber no contexto]";
+
+/// Procura o nome da ferramenta que gerou a chamada com `id_chamada` (F39.18).
+fn nome_da_ferramenta(mensagens: &[Mensagem], id_chamada: &str) -> String {
+    for m in mensagens {
+        if let Mensagem::Assistente { chamadas, .. } = m {
+            if let Some(c) = chamadas.iter().find(|c| c.id == id_chamada) {
+                return c.nome.clone();
+            }
+        }
+    }
+    "?".to_string()
+}
+
+/// Arquiva o texto inteiro na execução e devolve o marcador para pôr na conversa (F39.18).
+fn arquivar_texto(e: &mut Execucao, id_chamada: &str, texto: &str, motivo: &str) -> String {
+    let ferramenta = nome_da_ferramenta(&e.mensagens, id_chamada);
+    let chave = e
+        .arquivo_contexto
+        .arquivar(id_chamada, &ferramenta, texto, motivo);
+    e.arquivo_contexto
+        .itens
+        .iter()
+        .find(|item| item.chave == chave)
+        .map(arquivo_contexto::ArquivoContexto::marcador)
+        .unwrap_or_default()
+}
 /// Marca de um resultado podado (camada 1 do F35.8).
 const PODADO: &str = "caracteres podados do contexto";
 /// Resultado maior que isso (em caracteres), fora das últimas mensagens, é podado.
```
