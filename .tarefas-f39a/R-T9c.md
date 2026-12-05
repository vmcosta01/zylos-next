Você é revisor de código Rust do projeto zylos-next (agente de IA em Rust). Um OUTRO modelo escreveu a mudança (diff) abaixo a partir da especificação abaixo. Revise em duas etapas, nesta ordem:

1. Conformidade com a especificação: liste cada requisito da especificação e diga se o código cumpre (SIM/NÃO/PARCIAL), citando a função. Requisito faltando ou diferente é problema.
2. Qualidade: bugs (off-by-one, pânico possível, overflow, fatias de string em byte que não é limite de char, laços infinitos, divisão por zero), testes que não testam o que dizem, código que não compila com rustc estável ou que falha no `cargo clippy -- -D warnings`, desempenho ruim óbvio.

Formato da resposta:
- Primeira linha exatamente: `VEREDITO: APROVADO` ou `VEREDITO: CORRIGIR`.
- Depois a lista de conformidade (curta).
- Depois os problemas, numerados, cada um com: gravidade (alta/média/baixa), onde (função), o que está errado, e a correção exata (trecho de código substituto).
Não reescreva o arquivo inteiro. Não invente problemas: se estiver bom, aprove.

## Especificação
# Tarefa T9c (F39.24 + F39.25, ligação 3 de 3): a compactação mede quanto o resumo preservou e recusa resumo ruim

Já existe `crate::fidelidade` (importável como `fidelidade::...` em lib.rs):
```rust
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Fidelidade { pub variation_rate: f64, pub matching_rate: f64, pub alignment_gap: f64, pub palavras_original: usize, pub palavras_comprimido: usize }
pub fn medir(original: &str, comprimido: &str) -> Fidelidade;
pub fn perdeu_demais(f: &Fidelidade, teto_variacao: f64, piso_casamento: f64) -> bool;
pub fn limites_do_ambiente(get: &dyn Fn(&str) -> Option<String>) -> (f64, f64); // ZYLOS_COMPACTAR_TETO_VARIACAO / _PISO_CASAMENTO
```
Em `compactar_ate` (lib.rs), depois que `resumir(...)` devolve `Some((resumo, uso))`, e ANTES de trocar as partes da mensagem `i` pelo resumo:
1. Meça `let f = fidelidade::medir(&textos.join("\n"), &resumo);` e leia os limites com `fidelidade::limites_do_ambiente(&|k| std::env::var(k).ok())`.
2. Se `fidelidade::perdeu_demais(&f, teto, piso)`: NÃO ponha o resumo na conversa (o texto inteiro já está no arquivo da execução e a conversa já mostra o marcador `[arquivado chave=...]`); marque `recusado = true`. O gasto do resumo continua sendo somado (o modelo foi chamado).
3. Senão, segue como hoje (troca pelas partes `RESUMIDO ...`).
4. No passo `TipoPasso::Compactacao` (o `json!` com "removidos", "resumiu", "motivo", "foco"), acrescente `"fidelidade": f_opt` (Option<Fidelidade>, None quando não houve resumo) e `"resumo_recusado": recusado`.
5. Acrescente um teste no arquivo `crates/zylos-agente/src/fidelidade.rs` (dentro de `mod testes`, âncora `    use super::*;`) chamado `resumo_que_inventa_e_recusado_com_limites_padrao`: original com 30 palavras técnicas variadas, resumo com outras 20 palavras que não estão no original → `perdeu_demais` com os padrões é true; resumo que copia 15 palavras importantes do original → false.

Código atual em compactar_ate:

## Resultado: compila; todos os testes do crate passam. O rascunho do GPTAstra (GhostCLI) foi aplicado como veio. O teste de laço compacta_resumindo_com_o_modelo_barato quebrou, porque o resumo roteirizado ('o arquivo tem 8000 letras b') não usa nenhuma palavra do original e passou a ser recusado; o coordenador trocou o resumo roteirizado por um que usa palavras do original e acrescentou o teste resumo_que_inventa_e_recusado_e_o_texto_fica_arquivado. Diga também se os limites padrão (teto de variação 0,35, piso de casamento 0,25) são estritos demais para resumos abstrativos reais.

## Diff
```diff
diff --git a/crates/zylos-agente/src/fidelidade.rs b/crates/zylos-agente/src/fidelidade.rs
index 6abf677..e677ce4 100644
--- a/crates/zylos-agente/src/fidelidade.rs
+++ b/crates/zylos-agente/src/fidelidade.rs
@@ -184,6 +184,18 @@ pub fn limites_do_ambiente(get: &dyn Fn(&str) -> Option<String>) -> (f64, f64) {
 mod testes {
     use super::*;
 
+    #[test]
+    fn resumo_que_inventa_e_recusado_com_limites_padrao() {
+        let original = "sistema distribuido com arquitetura baseada em eventos utiliza mensageria assincrona para processamento de dados em tempo real garantindo alta disponibilidade tolerancia falhas escalabilidade horizontal cluster nodos replicacao particionamento consistencia eventual";
+        let (teto, piso) = limites_do_ambiente(&|_| None);
+        // Resumo com 20 palavras inventadas: recusado.
+        let resumo_ruim = "gato cachorro passarinho arvore rio montanha sol lua estrela nuvem chuva vento fogo terra mar oceano peixe flor pedra areia";
+        assert!(perdeu_demais(&medir(original, resumo_ruim), teto, piso));
+        // Resumo que copia 15 palavras importantes do original: aceito.
+        let resumo_bom = "sistema distribuido arquitetura eventos mensageria assincrona processamento dados tempo real disponibilidade tolerancia falhas escalabilidade cluster";
+        assert!(!perdeu_demais(&medir(original, resumo_bom), teto, piso));
+    }
+
     #[test]
     fn comprimido_igual_original() {
         let texto = "compactação de contexto rápido";
diff --git a/crates/zylos-agente/src/lib.rs b/crates/zylos-agente/src/lib.rs
index e1739ee..d4d14bf 100644
--- a/crates/zylos-agente/src/lib.rs
+++ b/crates/zylos-agente/src/lib.rs
@@ -3138,6 +3138,9 @@ impl Agente {
             }
         }
         let mut resumiu = false;
+        // F39.24/25: quanto o resumo preservou; resumo que perdeu demais não entra.
+        let mut recusado = false;
+        let mut f_opt: Option<fidelidade::Fidelidade> = None;
         // Camada 2: o que ainda não foi para a memória vai agora (podados já foram).
         let novos: Vec<String> = textos
             .iter()
@@ -3157,7 +3160,13 @@ impl Agente {
                         e.gasto.somar_custo(c);
                     }
                 }
-                if let Mensagem::ResultadoFerramenta { partes, .. } = &mut e.mensagens[i] {
+                let f = fidelidade::medir(&textos.join("\n"), &resumo);
+                let (teto, piso) = fidelidade::limites_do_ambiente(&|k| std::env::var(k).ok());
+                f_opt = Some(f);
+                if fidelidade::perdeu_demais(&f, teto, piso) {
+                    // O texto inteiro já está no arquivo da execução e a conversa mostra o marcador.
+                    recusado = true;
+                } else if let Mensagem::ResultadoFerramenta { partes, .. } = &mut e.mensagens[i] {
                     *partes = vec![Parte::texto(format!("{RESUMIDO} {resumo}"))];
                     resumiu = true;
                 }
@@ -3167,7 +3176,10 @@ impl Agente {
             tirar_raciocinio(e);
             let i = e.novo_passo(
                 TipoPasso::Compactacao,
-                json!({ "removidos": removidos, "resumiu": resumiu, "motivo": motivo, "foco": foco }),
+                json!({
+                    "removidos": removidos, "resumiu": resumiu, "motivo": motivo, "foco": foco,
+                    "fidelidade": f_opt, "resumo_recusado": recusado,
+                }),
             );
             e.fechar_passo(i);
             self.emitir(&EventoAgente::Compactou { removidos }, e).await;
diff --git a/crates/zylos-agente/tests/laco.rs b/crates/zylos-agente/tests/laco.rs
index 3439b89..cc87302 100644
--- a/crates/zylos-agente/tests/laco.rs
+++ b/crates/zylos-agente/tests/laco.rs
@@ -776,7 +776,9 @@ async fn compacta_resumindo_com_o_modelo_barato() {
         .collect();
     let resumidor = Roteiro::com(
         (0..6)
-            .map(|_| texto("o arquivo tem 8000 letras b"))
+            .map(|_| {
+                texto("dados.ler devolveu linhas de b; caracteres podados do contexto arquivado")
+            })
             .collect(),
     );
     let a = Agente::novo(Roteiro::com(rs), r).com_resumidor(resumidor);
@@ -792,12 +794,71 @@ async fn compacta_resumindo_com_o_modelo_barato() {
         .unwrap();
     assert_eq!(passo.detalhe["resumiu"], true);
     assert!(
-        resultados(&e)[0].1.contains("8000 letras"),
+        resultados(&e)[0].1.contains("devolveu linhas"),
         "{:?}",
         resultados(&e)[0]
     );
 }
 
+#[tokio::test]
+async fn resumo_que_inventa_e_recusado_e_o_texto_fica_arquivado() {
+    struct Enorme(Perfil);
+    #[async_trait]
+    impl Ferramenta for Enorme {
+        fn perfil(&self) -> &Perfil {
+            &self.0
+        }
+        async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
+            Ok(Saida::texto(format!("{}{}", a["i"], "b".repeat(8_000))))
+        }
+    }
+    let mut r = Registro::novo();
+    r.registrar(Enorme(Perfil::novo(
+        "dados.ler",
+        "",
+        json!({"type":"object"}),
+        Efeito::Leitura,
+    )))
+    .unwrap();
+    let rs = (0..6)
+        .map(|i| chamadas(&[("d", "dados.ler", json!({"i": i}))]))
+        .chain([texto("fim")])
+        .collect();
+    let resumidor = Roteiro::com(
+        (0..6)
+            .map(|_| texto("gato cachorro passarinho montanha estrela oceano"))
+            .collect(),
+    );
+    let a = Agente::novo(Roteiro::com(rs), r).com_resumidor(resumidor);
+    let mut p = pedido("x");
+    p.limites.max_tokens_contexto = 5_000;
+    let e = a.executar(p, CancellationToken::new()).await;
+    assert_eq!(e.estado, EstadoExecucao::Concluida);
+    // A poda (camada 1, F35.8) vem antes; o passo da compactação é o que tem `resumiu`.
+    let passo = e
+        .passos
+        .iter()
+        .find(|p| p.tipo == TipoPasso::Compactacao && p.detalhe.get("resumiu").is_some())
+        .unwrap();
+    assert_eq!(passo.detalhe["resumiu"], false);
+    assert_eq!(passo.detalhe["resumo_recusado"], true);
+    assert!(
+        passo.detalhe["fidelidade"]["variation_rate"]
+            .as_f64()
+            .unwrap()
+            > 0.35
+    );
+    // F39.18/25: o resumo ruim não entrou; o texto inteiro está no arquivo da execução.
+    let primeiro = &resultados(&e)[0].1;
+    assert!(!primeiro.contains("gato"), "{primeiro}");
+    assert!(primeiro.contains("[arquivado chave="), "{primeiro}");
+    assert!(e
+        .arquivo_contexto
+        .itens
+        .iter()
+        .any(|a| a.texto.contains(&"b".repeat(8_000))));
+}
+
 #[tokio::test]
 async fn aprovacao_vale_para_chamada_equivalente() {
     let c = Roteiro::com(vec![
```
