¦ use chrono::NaiveDate;
¦ use regex::Regex;
¦ use std::sync::OnceLock;
¦
¦ #[derive(Debug, Clone, PartialEq, Eq)]
¦ pub enum Tipo { Feriado, Facultativo, Suspensao, Prorrogacao }
¦
¦ #[derive(Debug, Clone, PartialEq, Eq)]
¦ pub struct Dia { pub data: NaiveDate, pub tipo: Tipo, pub alcance: String, pub motivo: String, pub fonte: String }
¦
¦ fn tipo_de(s: &str) -> Option<Tipo> {
¦ match s {
¦ "feriado" => Some(Tipo::Feriado),
¦ "facultativo" => Some(Tipo::Facultativo),
¦ "suspensao" => Some(Tipo::Suspensao),
¦ "prorrogacao" => Some(Tipo::Prorrogacao),
¦ _ => None,
¦ }
¦ }
¦
¦ fn tipo_para(s: &Tipo) -> &'static str {
¦ match s {
¦ Tipo::Feriado => "feriado",
¦ Tipo::Facultativo => "facultativo",
¦ Tipo::Suspensao => "suspensao",
¦ Tipo::Prorrogacao => "prorrogacao",
¦ }
¦ }
¦
¦ fn data_de(s: &str) -> Option<NaiveDate> {
¦ let p: Vec<&str> = s.split('-').collect();
¦ if p.len()!= 3 { return None; }
¦ let a: i32 = p.get(0)?.parse().ok()?;
¦ let m: u32 = p.get(1)?.parse().ok()?;
¦ let d: u32 = p.get(2)?.parse().ok()?;
¦ NaiveDate::from_ymd_opt(a, m, d)
¦ }
¦
¦ fn data_para(d: NaiveDate) -> String {
¦ format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day())
¦ }
¦
¦ pub fn ler(texto: &str) -> Result<Vec<Dia>, String> {
¦ let mut out: Vec<Dia> = Vec::new();
¦ for (i, linha) in texto.lines().enumerate() {
¦ let n = i + 1;
¦ let t = linha.trim();
¦ if t.is_empty() || t.starts_with('#') { continue; }
¦ let campos: Vec<&str> = t.split('|').map(|c| c.trim()).collect();
¦ if campos.len()!= 5 {
¦ return Err(format!("linha {}: esperados 5 campos separados por |", n));
¦ }
¦ let mut vazio = false;
¦ for c in &campos { if c.is_empty() { vazio = true; } }
¦ if vazio { return Err(format!("linha {}: campo vazio", n)); }
¦ let periodo: Vec<&str> = campos.get(0).unwrap_or(&"").split("..").collect();
¦ let tipo = match tipo_de(campos.get(1).unwrap_or(&"")) {
¦ Some(x) => x,
¦ None => return Err(format!("linha {}: tipo desconhecido", n)),
¦ };
¦ let alcance = campos.get(2).unwrap_or(&"").to_string();
¦ let motivo = campos.get(3).unwrap_or(&"").to_string();
¦ let fonte = campos.get(4).unwrap_or(&"").to_string();
¦ if periodo.len() == 1 {
¦ let data = match data_de(periodo.get(0).unwrap_or(&"")) {
¦ Some(d) => d,
¦ None => return Err(format!("linha {}: data invalida", n)),
¦ };
¦ out.push(Dia { data, tipo, alcance, motivo, fonte });
¦ } else if periodo.len() == 2 {
¦ let ini = match data_de(periodo.get(0).unwrap_or(&"")) {
¦ Some(d) => d,
¦ None => return Err(format!("linha {}: data inicial invalida", n)),
¦ };
¦ let fim = match data_de(periodo.get(1).unwrap_or(&"")) {
¦ Some(d) => d,
¦ None => return Err(format!("linha {}: data final invalida", n)),
¦ };
¦ if fim < ini { return Err(format!("linha {}: fim antes do comeco", n)); }
¦ let dias = (fim - ini).num_days() + 1;
¦ if dias > 366 { return Err(format!("linha {}: periodo maior que 366 dias", n)); }
¦ let mut cur = ini;
¦ loop {
¦ out.push(Dia { data: cur, tipo: tipo.clone(), alcance: alcance.clone(), motivo: motivo.clone(), fonte: fonte.clone() });
¦ if cur == fim { break; }
¦ cur = cur.succ_opt().unwrap_or(ini);¦ }
¦ } else {
¦ return Err(format!("linha {}: periodo invalido", n));¦ }
¦ }
¦ Ok(out)
¦ }
¦
¦ pub fn escrever(dias: &[Dia]) -> String {
¦ let mut v: Vec<&Dia> = dias.iter().collect();
¦ v.sort_by(|a, b| a.data.cmp(&b.data).then_with(|| tipo_para(&a.tipo).cmp(tipo_para(&b.tipo))).then_with(|| a.alcance.cmp(&b.alcance)).then_with(|| a.motivo.cmp(&b.motivo)).then_with(|| a.fonte.cmp(&b.fonte)));
¦ let mut s = String::new();
¦ for d in v {
¦ s.push_str(&format!("{} | {} | {} | {} | {}\n", data_para(d.data), tipo_para(&d.tipo), d.alcance, d.motivo, d.fonte));
¦ }
¦ s
¦ }
¦
¦ fn eh_tjes(tribunal: &str) -> bool {
¦ let n = crate::normas::sem_acento(tribunal);¦ n == "tjes" || n == "tribunal de justica do estado do espirito santo"
¦ }
¦
¦ pub fn embutido(tribunal: &str) -> Vec<Dia> {
¦ if !eh_tjes(tribunal) { return Vec::new(); }
¦ ler(include_str!("calendarios/tjes.txt")).unwrap_or_default()
¦ }
¦
¦ fn palavra_inteira(alvo: &str, texto: &str) -> bool {
¦ let mut ini = 0usize;
¦ while let Some(pos) = texto[ini..].find(alvo) {
¦ let a = ini + pos;
¦ let b = a + alvo.len();
¦ let antes_ok = a == 0 || !texto.get(..a).unwrap_or("").chars().last().map(|c| c.is_alphanumeric()).unwrap_or(false);
¦ let depois_ok = b >= texto.len() || !texto.get(b..).unwrap_or("").chars().next().map(|c| c.is_alphanumeric()).unwrap_or(false);¦ if antes_ok && depois_ok { return true; }
¦ ini = a + 1;
¦ }
¦ false
¦ }
¦
¦ pub fn vale_para(d: &Dia, orgao: &str) -> bool {
¦ let a = crate::normas::sem_acento(&d.alcance);
¦ let o = crate::normas::sem_acento(orgao);
¦ if a == "todos" { return true; }
¦ palavra_inteira(&a, &o)
¦ }
¦
¦ pub fn atualizar(antigos: &[Dia], novos: &[Dia]) -> Vec<Dia> {
¦ let anos: Vec<i32> = novos.iter().filter(|d| matches!(d.tipo, Tipo::Feriado | Tipo::Facultativo)).map(|d| d.data.year()).collect();
¦ let mut out: Vec<Dia> = Vec::new();
¦ for d in antigos {
¦ let eh_feriado = matches!(d.tipo, Tipo::Feriado | Tipo::Facultativo);
¦ if eh_feriado && anos.contains(&d.data.year()) { continue; }
¦ if !out.iter().any(|x| x.data == d.data && x.tipo == d.tipo && x.alcance == d.alcance) {
¦ out.push(d.clone());
¦ }
¦ }
¦ for d in novos {
¦ if!out.iter().any(|x| x.data == d.data && x.tipo == d.tipo && x.alcance == d.alcance) {
¦ out.push(d.clone());
¦ }
¦ }
¦ out
¦ }
¦
¦ #[cfg(test)]
¦ mod tests {
¦ use super::*;
¦ use chrono::NaiveDate;
¦
¦ fn dia(y: i32, m: u32, d: u32, tipo: Tipo, alcance: &str, motivo: &str, fonte: &str) -> Dia {
¦ Dia { data: NaiveDate::from_ymd_opt(y, m, d).unwrap(), tipo, alcance: alcance.to_string(), motivo: motivo.to_string(), fonte: fonte.to_string() }
¦ }
¦
¦ #[test]
¦ fn ida_e_volta() {
¦ let texto = "2026-04-13 | feriado | todos | Nossa Senhora da Penha | Ato Normativo TJES 176/2026\n2026-11-12..2026-11-13 | suspensao | todos | Instabilidade nacional | Ato Normativo TJES 210/2026\n";
¦ let dias = ler(texto).unwrap();
¦ assert_eq!(dias.len(), 3);
¦ let volta = ler(&escrever(&dias)).unwrap();
¦ assert_eq!(dias, volta);
¦ }
¦
¦ #[test]¦ fn linha_invalida_com_numero() {
¦ let texto = "# comentario\n2026-04-13 | feriado | todos | X | Y\n2026-13-01 | feriado | todos | X | Y\n";
¦ let e = ler(texto).unwrap_err();¦ assert!(e.contains('3'));
¦ }
¦
¦ #[test]
¦ fn alcance_palavra_inteira() {
¦ let d = dia(2026, 9, 8, Tipo::Feriado, "vitoria", "Nossa Senhora da Vitoria", "Ato 176/2026");¦ assert!(vale_para(&d, "Comarca de Vitoria - ES"));
¦ assert!(!vale_para(&d, "Comarca de Vitoria da Conquista"));
¦ let t = dia(2026, 4, 13, Tipo::Feriado, "todos", "Penha", "Ato 176/2026");
¦ assert!(vale_para(&t, "Qualquer orgao"));
¦ }
¦
¦ #[test]
¦ fn atualizar_troca_e_guarda_suspensao() {
¦ let antigos = vec![
¦ dia(2026, 10, 28, Tipo::Feriado, "todos", "Dia de Sao Judas Tadeu", "Ato 176/2026"),
¦ dia(2026, 11, 12, Tipo::Suspensao, "todos", "Instabilidade nacional", "Ato 210/2026"),
¦ ];
¦ let novos = vec![dia(2026, 10, 30, Tipo::Feriado, "todos", "Dia de Sao Judas Tadeu", "Ato 176/2026")];
¦ let r = atualizar(&antigos, &novos);
¦ assert!(r.iter().any(|d| d.data == NaiveDate::from_ymd_opt(2026, 10, 30, 0).unwrap_or(NaiveDate::from_ymd_opt(2026, 10, 30, 0).unwrap())));
¦ assert!(!r.iter().any(|d| d.data == NaiveDate::from_ymd_opt(2026, 10, 28, 0).unwrap_or(NaiveDate::from_ymd_opt(2026, 10, 28, 0).unwrap())));
¦ assert!(r.iter().any(|d| d.data == NaiveDate::from_ymd_opt(2026, 11, 12, 0).unwrap_or(NaiveDate::from_ymd_opt(2026, 11, 12, 0).unwrap()) && d.tipo == Tipo::Suspensao));
¦ }
¦
¦ #[test]
¦ fn trt17_vazio() {
¦ assert!(embutido("TRT17").is_empty());
¦ }
¦ }
¦ // FIM