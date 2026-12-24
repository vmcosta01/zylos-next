¦ // TRECHO: destinatario
¦ pub(crate) fn dirigido_a_terceiro(antes: &str) -> Option<String> {
¦ static R: OnceLock<Option<Regex>> = OnceLock::new();
¦ let r = R.get_or_init(|| {
¦ Regex::new(r"(?:intime-se|intimem-se|intimar|notifique-se|oficie-se|requisite-se|determino\s+(?:a|ao)|cumpra)\s+(?:(?:o|a|ao|a|os|as)\s+)?(?:(?:parte|requerido|requerida)\s+)?(municipio|estado|uniao|fazenda\s+publica|inss|autarquia|ente\s+publico|orgao|secretaria|autoridade|perito|cartorio|ministerio\s+publico|delegado|delegacia|autor|parte\s+autora|requerente|exequente|reu|executado|partes)\b").ok()
¦ });¦ let r = r.as_ref()?;
¦ let mut ultimo: Option<String> = None;
¦ for cap in r.captures_iter(antes) {
¦ let nome = cap.get(1).map(|m| m.as_str().to_string());
¦ match nome.as_deref() {
¦ Some("municipio" | "estado" | "uniao" | "fazenda publica" | "inss" | "autarquia" | "ente publico" | "orgao" | "secretaria" | "autoridade" | "perito" | "cartorio" | "ministerio publico" | "delegado" | "delegacia") => ultimo = nome,¦ _ => ultimo = None,
¦ }
¦ }
¦ ultimo
¦ }
¦ // TRECHO: audiencias
¦ pub fn audiencias(limpo: &str) -> Vec<(NaiveDate, Option<String>, String)> {
¦ static R1: OnceLock<Option<Regex>> = OnceLock::new();
¦ static R2: OnceLock<Option<Regex>> = OnceLock::new();
¦ let r1 = R1.get_or_init(|| Regex::new(r"audiencia.{0,120}?(\d{1,2})[/.](\d{1,2})[/.](\d{4})").ok());
¦ let r2 = R2.get_or_init(|| Regex::new(r"dia\s+(?:(\d{1,2})\s+de\s+(\w+)\s+de\s+(\d{4})|(\d{1,2})[/.](\d{1,2})[/.](\d{4}))[^;]{0,25}?(?:as\s+)?(\d{1,2})(?:h(\d{2})?|:(\d{2})| horas)?\s*(?:para\s+)?(?:a\s+)?(?:realizacao\s+d[ae]\s+)?audiencia").ok());
¦ let mut saida: Vec<(NaiveDate, Option<String>, String)> = Vec::new();
¦ for frase in frases(limpo) {
¦ let f = frase.to_lowercase();
¦ let f = crate::normas::sem_acento(&f);
¦ if let Some(r) = r1.as_ref() {
¦ for cap in r.captures_iter(&f) {
¦ let d = cap.get(1).and_then(|m| m.as_str().parse::<u32>().ok());
¦ let m = cap.get(2).and_then(|m| m.as_str().parse::<u32>().ok());
¦ let a = cap.get(3).and_then(|m| m.as_str().parse::<u32>().ok());
¦ if let (Some(d), Some(m), Some(a)) = (d, m, a) {
¦ if let Some(data) = NaiveDate::from_ymd_opt(a as i32, m, d) {
¦ let trecho = cap.get(0).map(|x| x.as_str().to_string()).unwrap_or_default();
¦ if !saida.iter().any(|(d2, _, _)| *d2 == data) {
¦ saida.push((data, None, trecho));
¦ }
¦ }
¦ }
¦ }
¦ }
¦ if let Some(r) = r2.as_ref() {
¦ for cap in r.captures_iter(&f) {
¦ let data = if let (Some(d), Some(mn), Some(a)) = (cap.get(1), cap.get(2), cap.get(3)) {
¦ mes(mn.as_str()).and_then(|mm| NaiveDate::from_ymd_opt(a.as_str().parse::<i32>().ok()?, mm, d.as_str().parse::<u32>().ok()?))
¦ } else if let (Some(d), Some(m), Some(a)) = (cap.get(4), cap.get(5), cap.get(6)) {
¦ NaiveDate::from_ymd_opt(a.as_str().parse::<i32>().ok()?, m.as_str().parse::<u32>().ok()?, d.as_str().parse::<u32>().ok()?)¦ } else { None };
¦ if let Some(data) = data {
¦ let hora = cap.get(7).and_then(|h| {
¦ let hh: u32 = h.as_str().parse().ok()?;
¦ let mm: u32 = cap.get(8).or(cap.get(9)).map(|x| x.as_str().parse().ok()).unwrap_or(Some(0))?;
¦ Some(format!("{:02}:{:02}", hh, mm))
¦ });
¦ let trecho = cap.get(0).map(|x| x.as_str().to_string()).unwrap_or_default();
¦ if !saida.iter().any(|(d2, h2, _)| *d2 == data && *h2 == hora) {
¦ saida.push((data, hora, trecho));
¦ }
¦ }
¦ }
¦ }
¦ }
¦ saida
¦ }
¦ // TRECHO: testes
¦ #[cfg(test)]
¦ mod tests_terceiro {
¦ use super::*;
¦ #[test]
¦ fn terceiro_municipio() {
¦ assert_eq!(dirigido_a_terceiro("intime-se o municipio para, em"), Some("municipio".to_string()));
¦ }
¦ #[test]
¦ fn terceiro_autor_depois() {
¦ assert_eq!(dirigido_a_terceiro("intime-se o autor para falar sobre a peticao do municipio, em"), None);
¦ }
¦ #[test]¦ fn terceiro_estado_depois_autor() {
¦ assert_eq!(dirigido_a_terceiro("intime-se o estado para cumprir em 48 horas e intime-se o autor para, em"), None);
¦ }
¦ #[test]
¦ fn audiencia_data_depois() {
¦ let r = audiencias("audiencia marcada para o dia 10/03/2026 as 14h30");
¦ assert_eq!(r.len(), 1);
¦ assert_eq!(r.get(0).map(|(d, _, _)| d.day()), Some(10));
¦ }
¦ #[test]
¦ fn audiencia_data_antes() {
¦ let r = audiencias("dia 10 de marco de 2026, as 14:30, audiencia de instrucao");
¦ assert_eq!(r.len(), 1);
¦ assert_eq!(r.get(0).map(|(_, h, _)| h.clone()), Some(Some("14:30".to_string())));
¦ }
¦ }
¦ // FIM