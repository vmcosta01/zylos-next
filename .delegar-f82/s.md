# Simplicidade desde o início (cole no pedido de ESCRITA à GhostCLI)

Junto de todo pedido de código ao GPTAstra, inclua este parágrafo:

> Escreva o código já simples: siga AGENTS.md e o estilo do código em volta; prefira o explícito
> e legível ao compacto e esperto; pouco aninhamento (retorno cedo, `?`); sem código, abstração
> ou comentário que não faz falta; nomes claros; nada de if/else ou match aninhados demais nem
> encadeamentos densos de uma linha; não junte responsabilidades numa função; mude só o
> necessário para a tarefa. Pergunte "essas partes deveriam mudar juntas?": o que muda junto
> fica junto; não crie ligações escondidas (cópia de lógica ou valor, global lido por outro
> módulo, convenção implícita), ligações desnecessárias (depender de detalhes internos, importar
> algo mais volátil), sobras (embrulho que só repassa, extensão para o que nunca varia, código
> morto) nem casos especiais (if para um valor, erro engolido, espera para contornar).
> Teste novo guarda comportamento: falha numa regressão e só nela, valor esperado escrito à
> mão, sem estado privado nem ordem interna, sem repetir outro teste (critérios da skill
> prune-tests, caldoai/skills, MIT).

A passada abaixo continua depois dos testes, para arrematar.

# Na revisão (Opus 5.5), acrescente ao pedido

> Além de defeitos, aponte no código novo: ligações escondidas, ligações desnecessárias, sobras
> e casos especiais (critérios da skill untangle-codebase, caldoai/skills, MIT), com arquivo:linha.

# Passe de simplificação (code-simplifier da Anthropic, adaptado) — para usar pela GhostCLI

Uso nas threads do zylos-next: depois que a tarefa foi escrita e os testes passaram, e ANTES da
revisão por outro modelo, mande o diff da tarefa numa conversa nova da GhostCLI (modelo de
escrita: gpt-6-astra) com o texto abaixo. Aplique os blocos, rode de novo os testes que valem
para a tarefa e desfaça qualquer bloco que derrube um teste. Depois siga para a revisão (Opus 5.5).
Fonte: anthropics/claude-plugins-official, plugins/code-simplifier (Apache-2.0).

---

Você é um especialista em simplificação de código. Simplifique SÓ o código que mudou no diff
anexado, deixando-o mais claro, consistente e fácil de manter, sem mudar o que ele faz.

1. Preserve a funcionalidade: saídas, erros, efeitos colaterais, API pública e ordem dos efeitos
   ficam iguais. Nunca mude o que o código faz, só como faz.
2. Siga as regras do projeto (AGENTS.md, textos e comentários em português, tudo em Rust) e o
   estilo do código em volta.
3. Clareza: menos aninhamento, sem código ou abstração redundante, nomes claros, lógica
   relacionada junta, sem comentários que só repetem o código. Evite if/else e match aninhados
   demais e encadeamentos densos de uma linha; explícito é melhor que compacto demais.
4. Rust: `?` em vez de match de propagação manual, early return, iteradores quando ficam mais
   claros que laços (e laços quando ficam mais claros). Não adicione unwrap/expect, não troque
   tipos públicos, não mexa em unsafe nem em código gerado.
5. Equilíbrio: nada esperto demais, não junte responsabilidades, não remova abstrações úteis,
   não troque leitura por menos linhas.
6. Se nada vale a pena, responda só "NADA A SIMPLIFICAR".

Responda só com blocos, sem prosa:
=== BUSCAR <caminho>
<texto exato atual>
=== TROCAR
<texto novo>
=== FIM
Depois dos blocos, uma linha por bloco: o que mudou e por quê.

Responda com no máximo 5 blocos BUSCAR/TROCAR, só onde a simplificação é clara e o comportamento não muda. Diff:
diff --git a/crates/zylos-juridico/src/ordem_teor.rs b/crates/zylos-juridico/src/ordem_teor.rs
index 675b7847..021f1486 100644
--- a/crates/zylos-juridico/src/ordem_teor.rs
+++ b/crates/zylos-juridico/src/ordem_teor.rs
@@ -67,6 +67,49 @@ fn acha(fr: &[String], p: impl Fn(&str) -> bool) -> Option<usize> {
     fr.iter().position(|s| p(s))
 }
 
+/// Palavras de crime no órgão ou na classe.
+const CRIME: &[&str] = &["penal", "criminal", "crime", "violencia domestica"];
+/// Classes que são sempre penais.
+const CLASSE_PENAL: &[&str] = &[
+    "habeas corpus",
+    "inquerito policial",
+    "ato infracional",
+    "socioeducativa",
+    "infancia",
+    "flagrante",
+    "prisao preventiva",
+    "prisao temporaria",
+    "liberdade provisoria",
+    "termo circunstanciado",
+    "execucao da pena",
+    "medidas protetivas",
+];
+fn tem_crime(s: &str) -> bool {
+    tem(s, CRIME) && !s.contains("nao criminal")
+}
+/// Classe civil: decide antes do órgão.
+fn classe_civil(c: &str) -> bool {
+    tem(
+        c,
+        &[
+            "civel",
+            "fazenda publica",
+            "procedimento comum",
+            "cumprimento de sentenca",
+            "execucao fiscal",
+            "titulo extrajudicial",
+            "monitoria",
+            "mandado de seguranca",
+            "alimentos",
+            "divorcio",
+            "inventario",
+            "usucapiao",
+            "despejo",
+            "embargos de terceiro",
+            "busca e apreensao em alienacao",
+        ],
+    )
+}
 /// O ramo do processo, pelo tribunal, pela classe e pelo órgão.
 pub fn regime(tribunal: &str, orgao: &str, classe: &str) -> Regime {
     let t = sem_acento(tribunal);
@@ -78,24 +121,12 @@ pub fn regime(tribunal: &str, orgao: &str, classe: &str) -> Regime {
     if t.starts_with("tre") || t == "tse" {
         return Regime::Eleitoral;
     }
-    // "Vara Cível e Criminal" não diz a matéria: aí só a classe decide.
-    let crime = |s: &str| {
-        tem(s, &["penal", "criminal", "crime", "violencia domestica"])
-            && !s.contains("nao criminal")
-    };
-    if crime(&c)
-        || tem(
-            &c,
-            &[
-                "habeas corpus",
-                "inquerito policial",
-                "ato infracional",
-                "socioeducativa",
-                "infancia",
-            ],
-        )
-        || (crime(&o) && !o.contains("civel"))
-    {
+    // A classe decide primeiro.
+    if tem(&c, CLASSE_PENAL) || tem_crime(&c) {
+        return Regime::Penal;
+    }
+    // O órgão que também julga matéria civil não diz qual é o caso ([`pode_ser_penal`]).
+    if tem_crime(&o) && !classe_civil(&c) && !tem(&o, &["civel", "fazenda publica"]) {
         return Regime::Penal;
     }
     if o.contains("juizado")
@@ -107,6 +138,12 @@ pub fn regime(tribunal: &str, orgao: &str, classe: &str) -> Regime {
     }
     Regime::Comum
 }
+/// Órgão com palavra de crime e classe nem civil nem penal.
+pub fn pode_ser_penal(orgao: &str, classe: &str) -> bool {
+    let o = sem_acento(orgao);
+    let c = sem_acento(classe);
+    tem_crime(&o) && !classe_civil(&c) && !tem(&c, CLASSE_PENAL) && !tem_crime(&c)
+}
 
 /// O que o teor pede e os prazos da lei. As frases vêm de [`crate::prazo_escrito::frases`].
 pub fn ordem(frases: &[String], classe: &str) -> Ordem {
@@ -450,3 +487,45 @@ fn decisao(fr: &[String]) -> Option<(Ordem, bool)> {
     o.nota = Some("decisão que julgou embargos de declaração: o prazo do recurso contra a decisão embargada recomeça do zero (art. 1.026 do CPC); veja qual era a decisão");
     Some((o, true))
 }
+
+#[cfg(test)]
+mod tests_regime {
+    use super::*;
+    #[test]
+    fn juizado_fazenda() {
+        assert_eq!(
+            regime(
+                "",
+                "Juizado Especial Criminal e Fazenda Pública",
+                "Procedimento do Juizado Especial da Fazenda Pública"
+            ),
+            Regime::Juizado
+        );
+    }
+    #[test]
+    fn vara_criminal_sem_classe() {
+        assert_eq!(regime("", "Vara Criminal", ""), Regime::Penal);
+    }
+    #[test]
+    fn vara_criminal_classe_civil() {
+        assert_eq!(
+            regime("", "Vara Criminal", "Cumprimento de Sentença"),
+            Regime::Comum
+        );
+    }
+    #[test]
+    fn plantao_flagrante() {
+        assert_eq!(
+            regime("", "Plantão", "Auto de Prisão em Flagrante"),
+            Regime::Penal
+        );
+    }
+    #[test]
+    fn vara_criminal_fazenda() {
+        assert_ne!(
+            regime("", "Vara Criminal e Fazenda Pública", ""),
+            Regime::Penal
+        );
+        assert!(pode_ser_penal("Vara Criminal e Fazenda Pública", ""));
+    }
+}
diff --git a/crates/zylos-juridico/src/prazo_escrito.rs b/crates/zylos-juridico/src/prazo_escrito.rs
index 4abc4345..d026f724 100644
--- a/crates/zylos-juridico/src/prazo_escrito.rs
+++ b/crates/zylos-juridico/src/prazo_escrito.rs
@@ -3,7 +3,7 @@
 
 use crate::normas::sem_acento;
 use chrono::NaiveDate;
-use regex::Regex;
+use regex::{Captures, Regex};
 use std::sync::OnceLock;
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 /// Em que o prazo é contado.
@@ -20,6 +20,10 @@ pub struct Escrito {
     pub unidade: Unidade,
     pub trecho: String,
     pub frase: usize,
+    /// O juiz escreveu "úteis": vale em qualquer ramo.
+    pub uteis: bool,
+    /// A quem o prazo foi dado, quando é ente público ou auxiliar do juízo, e não a parte.
+    pub terceiro: Option<String>,
 }
 static HTML: OnceLock<Option<Regex>> = OnceLock::new();
 fn html() -> Option<&'static Regex> {
@@ -173,17 +177,12 @@ fn outro_assunto(antes: &str) -> bool {
 /// frase). Algarismo e extenso que divergem viram dois prazos.
 pub fn achar(limpo: &str) -> Vec<Escrito> {
     let mut saida: Vec<Escrito> = Vec::new();
-    let mut por = |quantidade: u32, unidade: Unidade, trecho: &str, frase: usize| {
-        if !saida
-            .iter()
-            .any(|e| (e.quantidade, e.unidade, e.frase) == (quantidade, unidade, frase))
-        {
-            saida.push(Escrito {
-                quantidade,
-                unidade,
-                trecho: trecho.trim().to_owned(),
-                frase,
-            });
+    let mut por = |e: Escrito| {
+        if !saida.iter().any(|x| {
+            (x.quantidade, x.unidade, x.frase, &x.terceiro)
+                == (e.quantidade, e.unidade, e.frase, &e.terceiro)
+        }) {
+            saida.push(e);
         }
     };
     let (Some(prazo), Some(data)) = (regex_prazo(), regex_data()) else {
@@ -193,7 +192,8 @@ pub fn achar(limpo: &str) -> Vec<Escrito> {
         for cap in prazo.captures_iter(frase) {
             let Some(m) = cap.get(0) else { continue };
             let modo = cap.name("mod").map_or("", |x| x.as_str());
-            if modo == "-multa" || outro_assunto(frase.get(..m.start()).unwrap_or_default()) {
+            let antes = frase.get(..m.start()).unwrap_or_default();
+            if modo == "-multa" || outro_assunto(antes) {
                 continue;
             }
             let unidade = if cap.name("u").is_some_and(|u| u.as_str().starts_with('h')) {
@@ -212,23 +212,112 @@ pub fn achar(limpo: &str) -> Vec<Escrito> {
                 .or(cap.name("x2"))
                 .and_then(|x| extenso(x.as_str()));
             for q in [algarismo, palavra].into_iter().flatten() {
-                por(q, unidade, m.as_str(), i);
+                por(Escrito {
+                    quantidade: q,
+                    unidade,
+                    trecho: m.as_str().trim().to_owned(),
+                    frase: i,
+                    uteis: modo == " uteis",
+                    terceiro: dirigido_a_terceiro(antes),
+                });
             }
         }
         for cap in data.captures_iter(frase) {
-            let n = |k: usize| cap.get(k).and_then(|x| x.as_str().parse::<u32>().ok());
-            let mes = n(2).or_else(|| cap.get(5).and_then(|x| mes(x.as_str())));
-            let (Some(dia), Some(mes), Some(ano)) = (n(1).or(n(4)), mes, n(3).or(n(6))) else {
+            if let (Some(d), Some(m)) = (data_de(&cap), cap.get(0)) {
+                por(Escrito {
+                    quantidade: 0,
+                    unidade: Unidade::Ate(d),
+                    trecho: m.as_str().trim().to_owned(),
+                    frase: i,
+                    uteis: false,
+                    terceiro: dirigido_a_terceiro(frase.get(..m.start()).unwrap_or_default()),
+                });
+            }
+        }
+    }
+    saida
+}
+/// A data dos grupos 1 a 6 de [`DATA`].
+fn data_de(cap: &Captures<'_>) -> Option<NaiveDate> {
+    let n = |k: usize| cap.get(k).and_then(|x| x.as_str().parse::<u32>().ok());
+    let mes = n(2).or_else(|| cap.get(5).and_then(|x| mes(x.as_str())))?;
+    let ano = i32::try_from(n(3).or(n(6))?).ok()?;
+    NaiveDate::from_ymd_opt(ano, mes, n(1).or(n(4))?)
+}
+/// Quem recebeu a última ordem antes do prazo, se for ente público ou auxiliar do juízo. Na
+/// dúvida (a parte também aparece entre a ordem e o prazo), `None`: o prazo é tratado como seu.
+fn dirigido_a_terceiro(antes: &str) -> Option<String> {
+    static R: OnceLock<Option<(Regex, Regex, Regex)>> = OnceLock::new();
+    let (ordem, ente, parte) = R
+        .get_or_init(|| {
+            Some((
+                Regex::new(r"\b(?:intim(?:e-se|em-se|ar|o)|notifi(?:que|quem)-se|notificar|oficie-se|requisite-se|determino|cumpra(?:-se)?|cit(?:e-se|em-se|ar))\b").ok()?,
+                Regex::new(r"^,? ?(?:pessoalmente )?(?:(?:a|ao|aos|o|os|as) )?(?:parte )?(?:(?:requerid|executad|demandad|impetrad)[oa] )?(municipio|estado|uniao|fazenda publica|inss|autarquia|ente publico|orgao|secretaria|autoridade|perit[oa]|cartorio|ministerio publico|delegad[oa]|delegacia)\b(?: (?:reu|re|requerid[oa]|executad[oa]|demandad[oa]|impetrad[oa])\b)?").ok()?,
+                Regex::new(r"\b(?:partes?|autor(?:a|es)?|reus?|res?|requer(?:entes?|id[oa]s?)|exequentes?|executad[oa]s?|demandad[oa]s?|impetrantes?|embargantes?|embargad[oa]s?|apelad[oa]s?|agravad[oa]s?|recorrid[oa]s?|advogad[oa]s?|patron[oa]s?|defesa|defensoria|interessad[oa]s?)\b").ok()?,
+            ))
+        })
+        .as_ref()?;
+    let resto = antes.get(ordem.find_iter(antes).last()?.end()..)?;
+    let cap = ente.captures(resto)?;
+    let depois = resto.get(cap.get(0)?.end()..)?;
+    (!parte.is_match(depois)).then(|| cap.get(1).map(|m| m.as_str().to_owned()))?
+}
+/// Uma audiência que o teor marca.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct Audiencia {
+    pub data: NaiveDate,
+    /// "14:30".
+    pub hora: Option<String>,
+    pub trecho: String,
+}
+/// As audiências marcadas no teor já limpo, com a hora quando houver.
+pub fn audiencias(limpo: &str) -> Vec<Audiencia> {
+    let mut saida: Vec<Audiencia> = Vec::new();
+    let Some(regras) = regex_audiencia() else {
+        return saida;
+    };
+    for frase in frases(limpo).iter().filter(|f| f.contains("audiencia")) {
+        for cap in regras.iter().flat_map(|re| re.captures_iter(frase)) {
+            let (Some(data), Some(m)) = (data_de(&cap), cap.get(0)) else {
                 continue;
             };
-            let ano = i32::try_from(ano).unwrap_or_default();
-            if let (Some(d), Some(m)) = (NaiveDate::from_ymd_opt(ano, mes, dia), cap.get(0)) {
-                por(0, Unidade::Ate(d), m.as_str(), i);
+            let hora = cap.get(7).and_then(|h| {
+                let h: u32 = h.as_str().parse().ok().filter(|h| *h < 24)?;
+                Some(format!(
+                    "{h:02}:{}",
+                    cap.get(8).map_or("00", |x| x.as_str())
+                ))
+            });
+            match saida.iter_mut().find(|a| a.data == data) {
+                Some(a) if a.hora.is_none() || a.hora == hora || hora.is_none() => {
+                    a.hora = a.hora.take().or(hora);
+                }
+                _ => saida.push(Audiencia {
+                    data,
+                    hora,
+                    trecho: m.as_str().trim().to_owned(),
+                }),
             }
         }
     }
     saida
 }
+/// A audiência antes da data, depois dela ou remarcada na mesma frase.
+fn regex_audiencia() -> Option<&'static [Regex; 3]> {
+    static R: OnceLock<Option<[Regex; 3]>> = OnceLock::new();
+    R.get_or_init(|| {
+        let quando = format!(r"\b{DATA}(?:[^;\d]{{0,25}}\b(\d{{1,2}})(?: ?horas|h|:)(\d{{2}})?)?");
+        Some([
+            Regex::new(&format!(r"audiencia[^;]{{0,120}}?{quando}")).ok()?,
+            Regex::new(&format!(r"{quando}[^;]{{0,60}}?audiencia")).ok()?,
+            Regex::new(&format!(
+                r"(?:redesign|remarc|adi)[^;]{{0,60}}?para[^;]{{0,30}}?{quando}"
+            ))
+            .ok()?,
+        ])
+    })
+    .as_ref()
+}
 fn mes(nome: &str) -> Option<u32> {
     const MESES: [&str; 12] = [
         "janeiro",
@@ -259,12 +348,12 @@ r"(?:\bprazo\b[^0-9.;]{{0,25}}?|\bem ate |\bem |\bdentro de |\bdentro em |\bno m
 })
 .as_ref()
 }
+/// Uma data em algarismos (grupos 1 a 3) ou com o mês por extenso (4 a 6).
+const DATA: &str = r"(?:(\d{1,2})[/.](\d{1,2})[/.](\d{4})|(\d{1,2})º? de ([a-z]+) de (\d{4}))";
 fn regex_data() -> Option<&'static Regex> {
     static R: OnceLock<Option<Regex>> = OnceLock::new();
-    R.get_or_init(|| {
-Regex::new(r"\bate (?:o dia )?(?:(\d{1,2})[/.](\d{1,2})[/.](\d{4})|(\d{1,2})º? de ([a-z]+) de (\d{4}))").ok()
-})
-.as_ref()
+    R.get_or_init(|| Regex::new(&format!(r"\bate (?:o dia )?{DATA}")).ok())
+        .as_ref()
 }
 /// O marco de onde o prazo corre, quando o teor diz que não é a publicação.
 pub fn outro_comeco(limpo: &str) -> Option<String> {
@@ -295,3 +384,47 @@ fn regex_comeco() -> Option<&'static Regex> {
     R.get_or_init(|| Regex::new(r"(?:contad[oa]s?|a contar|a partir) d[aeo] ([^.;]{1,40})").ok())
         .as_ref()
 }
+
+#[cfg(test)]
+mod testes {
+    use super::*;
+
+    #[test]
+    fn so_e_de_terceiro_quando_a_ultima_ordem_e_dele() {
+        let t = |s: &str| dirigido_a_terceiro(s);
+        assert_eq!(t("intime-se o municipio para, "), Some("municipio".into()));
+        assert_eq!(
+            t("intime-se a parte requerida estado reu para cumprir, "),
+            Some("estado".into())
+        );
+        for seu in [
+            "intime-se o autor para falar sobre a peticao do municipio, ",
+            "intime-se o estado para cumprir em 48 horas e intime-se o autor para, ",
+            "intime-se o municipio em 48 horas e a parte autora ",
+            "intime-se o estado em 48 horas e, apos, intime-se a re para, ",
+            "manifeste-se o autor, ",
+        ] {
+            assert_eq!(t(seu), None, "{seu}");
+        }
+    }
+
+    #[test]
+    fn audiencia_com_data_e_hora() {
+        for (teor, dia, hora) in [
+            ("Designo audiência de conciliação para o dia 10/03/2026, às 14h30.", 10, Some("14:30")),
+            ("Fica designado o dia 11 de março de 2026, às 9 horas, para a realização da audiência.", 11, Some("09:00")),
+            ("Audiência de instrução em 12.03.2026.", 12, None),
+            ("A audiência fica redesignada para 13/03/2026 às 08:15.", 13, Some("08:15")),
+        ] {
+            let a = audiencias(&limpar(teor));
+            assert_eq!(a.len(), 1, "{teor}");
+            assert_eq!(Some(a[0].data), NaiveDate::from_ymd_opt(2026, 3, dia), "{teor}");
+            assert_eq!(a[0].hora.as_deref(), hora, "{teor}");
+        }
+        assert!(audiencias("manifeste-se ate o dia 10/03/2026.").is_empty());
+        let duas = audiencias(&limpar(
+            "A audiência do dia 10/03/2026 fica redesignada para o dia 20/03/2026, às 15h.",
+        ));
+        assert_eq!(duas.len(), 2);
+    }
+}
diff --git a/crates/zylos-juridico/src/prazo_teor.rs b/crates/zylos-juridico/src/prazo_teor.rs
index fbf9682e..e67b15b6 100644
--- a/crates/zylos-juridico/src/prazo_teor.rs
+++ b/crates/zylos-juridico/src/prazo_teor.rs
@@ -3,8 +3,8 @@
 
 use crate::calendario::{Calendario, SemExpediente};
 use crate::djen::Datas;
-use crate::ordem_teor::{ordem, regime, PrazoLegal, Regime};
-use crate::prazo_escrito::{achar, frases, limpar, outro_comeco, Escrito, Unidade};
+use crate::ordem_teor::{ordem, pode_ser_penal, regime, PrazoLegal, Regime};
+use crate::prazo_escrito::{achar, audiencias, frases, limpar, outro_comeco, Escrito, Unidade};
 use chrono::{Duration, NaiveDate};
 
 #[derive(Debug, Clone, Copy, Default)]
@@ -22,17 +22,19 @@ pub struct Conta {
     pub vencimento: NaiveDate,
     pub como: String,
     pub escrito: bool,
+    /// A quem o prazo foi dado, quando não é a parte.
+    pub terceiro: Option<String>,
 }
 
 #[derive(Debug, Clone, Default, PartialEq, Eq)]
-/// As contas possíveis, a mais cedo primeiro. Sem contas: não se sabe o prazo.
+/// As contas possíveis, as da parte antes das de terceiro e a mais cedo primeiro. Sem contas: não se sabe o prazo.
 pub struct Prazo {
     pub peca: Option<&'static str>,
     pub contas: Vec<Conta>,
     pub avisos: Vec<String>,
 }
 
-fn aviso_regime(r: Regime) -> Option<String> {
+fn aviso_regime(r: Regime, houve_corridos: bool) -> Option<String> {
     let (nome, corridos) = match r {
         Regime::Comum => return None,
         Regime::Juizado => ("juizado", false),
@@ -40,7 +42,7 @@ fn aviso_regime(r: Regime) -> Option<String> {
         Regime::Eleitoral => ("a Justiça Eleitoral", true),
         Regime::Penal => ("processo penal ou da infância", true),
     };
-    let conta = if corridos {
+    let conta = if corridos && houve_corridos {
         "; contei em dias corridos"
     } else {
         ""
@@ -59,13 +61,14 @@ fn texto_unidade(u: Unidade) -> &'static str {
     }
 }
 
-fn conta_escrita(e: &Escrito, datas: &Datas, cal: &Calendario, reg: Regime) -> Option<Conta> {
+fn conta_escrita(e: &Escrito, datas: &Datas, cal: &Calendario, corridos: bool) -> Option<Conta> {
     if e.quantidade == 0 && !matches!(e.unidade, Unidade::Ate(_)) {
         return None;
     }
-    let unidade = match (e.unidade, reg) {
-        (Unidade::DiasUteis, Regime::Penal | Regime::Eleitoral) => Unidade::DiasCorridos,
-        (u, _) => u,
+    let unidade = if corridos && !e.uteis && matches!(e.unidade, Unidade::DiasUteis) {
+        Unidade::DiasCorridos
+    } else {
+        e.unidade
     };
     let mais = |d: NaiveDate, n: u32| {
         let d = d.checked_add_signed(Duration::days(i64::from(n)))?;
@@ -80,7 +83,7 @@ fn conta_escrita(e: &Escrito, datas: &Datas, cal: &Calendario, reg: Regime) -> O
         Unidade::Ate(d) if d < datas.publicacao => return None,
         Unidade::Ate(d) => d,
     };
-    let como = match unidade {
+    let mut como = match unidade {
         Unidade::Ate(_) => format!("data escrita no teor: «{}»", e.trecho),
         _ => format!(
             "{} {}, prazo escrito no teor: «{}»",
@@ -89,10 +92,14 @@ fn conta_escrita(e: &Escrito, datas: &Datas, cal: &Calendario, reg: Regime) -> O
             e.trecho
         ),
     };
+    if let Some(t) = &e.terceiro {
+        como.push_str(&format!(", dado a «{t}»"));
+    }
     Some(Conta {
         vencimento,
         como,
         escrito: true,
+        terceiro: e.terceiro.clone(),
     })
 }
 
@@ -113,6 +120,7 @@ fn conta_legal(p: &PrazoLegal, datas: &Datas, cal: &Calendario) -> Conta {
         vencimento,
         como,
         escrito: false,
+        terceiro: None,
     }
 }
 
@@ -130,6 +138,69 @@ fn tem_recesso(cal: &Calendario, inicio: NaiveDate, fim: NaiveDate) -> bool {
     false
 }
 
+fn avisos_audiencias(limpo: &str, datas: &Datas) -> Vec<String> {
+    audiencias(limpo)
+        .into_iter()
+        .filter(|a| a.data >= datas.publicacao)
+        .map(|a| {
+            let hora = a.hora.map(|h| format!(" às {h}")).unwrap_or_default();
+            let dia = a.data.format("%d/%m/%Y");
+            format!("audiência marcada para {dia}{hora}: «{}»", a.trecho)
+        })
+        .collect()
+}
+
+/// As contas de cada prazo escrito e se alguma saiu em dias corridos por causa do ramo.
+fn contas_escritas(
+    escritos: &[Escrito],
+    datas: &Datas,
+    cal: &Calendario,
+    reg: Regime,
+    misto: bool,
+) -> (Vec<Conta>, bool) {
+    let corridos = matches!(reg, Regime::Penal | Regime::Eleitoral);
+    let mut contas = Vec::new();
+    let mut mudou = false;
+    for e in escritos {
+        let muda = matches!(e.unidade, Unidade::DiasUteis) && !e.uteis;
+        contas.extend(conta_escrita(e, datas, cal, corridos));
+        if muda && misto && !corridos {
+            contas.extend(conta_escrita(e, datas, cal, true));
+        }
+        mudou |= muda && (corridos || misto);
+    }
+    (contas, mudou)
+}
+
+fn aviso_terceiro(contas: &[Conta]) -> Option<String> {
+    let t = contas.iter().find_map(|c| c.terceiro.as_deref())?;
+    Some(if contas.iter().any(|c| c.terceiro.is_none()) {
+        format!("o prazo dado a «{t}» aparece por último; se você defende quem recebeu essa ordem, ele é o seu")
+    } else {
+        format!("o prazo escrito foi dado a «{t}»; confira se há algum para a sua parte")
+    })
+}
+
+/// As contas da parte antes das de terceiro e, em cada grupo, a mais cedo primeiro.
+fn ordenar_e_unir(mut contas: Vec<Conta>) -> Vec<Conta> {
+    // As escritas entraram antes: com o mesmo vencimento, a escrita vem primeiro no texto.
+    contas.sort_by_key(|c| (c.terceiro.is_some(), c.vencimento));
+    let mut unidas: Vec<Conta> = Vec::new();
+    for c in contas {
+        match unidas.last_mut() {
+            Some(u)
+                if u.vencimento == c.vencimento && u.terceiro.is_some() == c.terceiro.is_some() =>
+            {
+                u.como.push_str(" · também ");
+                u.como.push_str(&c.como);
+                u.escrito |= c.escrito;
+            }
+            _ => unidas.push(c),
+        }
+    }
+    unidas
+}
+
 /// Os vencimentos estimados de uma intimação.
 pub fn calcular(o: &Origem<'_>, datas: &Datas, cal: &Calendario) -> Prazo {
     let limpo = limpar(o.texto);
@@ -140,12 +211,8 @@ pub fn calcular(o: &Origem<'_>, datas: &Datas, cal: &Calendario) -> Prazo {
     let ord = ordem(&fr, o.classe);
     let esc = achar(&limpo);
     let reg = regime(o.tribunal, o.orgao, o.classe);
-    let mut contas: Vec<Conta> = Vec::new();
-    for e in &esc {
-        if let Some(c) = conta_escrita(e, datas, cal, reg) {
-            contas.push(c);
-        }
-    }
+    let misto = pode_ser_penal(o.orgao, o.classe) && reg != Regime::Penal;
+    let (mut contas, corridos) = contas_escritas(&esc, datas, cal, reg, misto);
     if reg == Regime::Comum {
         let tem_escrito_na_frase = esc.iter().any(|e| Some(e.frase) == ord.frase);
         for p in &ord.legais {
@@ -155,23 +222,13 @@ pub fn calcular(o: &Origem<'_>, datas: &Datas, cal: &Calendario) -> Prazo {
             contas.push(conta_legal(p, datas, cal));
         }
     }
-    // As escritas entraram antes: com o mesmo vencimento, a escrita vem primeiro no texto.
-    contas.sort_by_key(|c| c.vencimento);
-    let mut unidas: Vec<Conta> = Vec::new();
-    for c in contas {
-        match unidas.last_mut() {
-            Some(u) if u.vencimento == c.vencimento => {
-                u.como.push_str(" · também ");
-                u.como.push_str(&c.como);
-                u.escrito |= c.escrito;
-            }
-            _ => unidas.push(c),
-        }
-    }
-    let mut avisos: Vec<String> = Vec::new();
-    if unidas.len() > 1 {
+    let unidas = ordenar_e_unir(contas);
+    let mut avisos = avisos_audiencias(&limpo, datas);
+    let n_parte = unidas.iter().filter(|c| c.terceiro.is_none()).count();
+    if n_parte > 1 {
         avisos.push("há mais de um prazo possível; o de cima é o mais cedo. Resolve lendo o inteiro teor: qual ato é seu e qual prazo o juiz fixou".to_string());
     }
+    avisos.extend(aviso_terceiro(&unidas));
     if let Some(n) = ord.nota {
         avisos.push(n.to_string());
     }
@@ -181,7 +238,10 @@ pub fn calcular(o: &Origem<'_>, datas: &Datas, cal: &Calendario) -> Prazo {
             t
         ));
     }
-    avisos.extend(aviso_regime(reg));
+    if misto {
+        avisos.push("o órgão também julga processo criminal e a classe não diz qual é o caso; no criminal, o prazo corre em dias corridos".to_string());
+    }
+    avisos.extend(aviso_regime(reg, corridos));
     if unidas
         .iter()
         .any(|c| tem_recesso(cal, datas.disponibilizacao, c.vencimento))
