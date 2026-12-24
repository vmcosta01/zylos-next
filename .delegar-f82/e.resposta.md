¦ // feriados_tjes.rs
¦ use chrono::{Datelike, NaiveDate};
¦ use regex::Regex;
¦ use std::sync::OnceLock;
¦ use crate::calendario_tribunal::{Dia, Tipo};
¦ fn re(p: &str) -> &'static Option<Regex> { static C: std::sync::OnceLock<Option<Regex>> = std::sync::OnceLock::new(); C.get_or_init(|| Regex::new(p).ok()) }
¦ fn re_sec() -> &'static Option<Regex> { static R: OnceLock<Option<Regex>> = OnceLock::new(); R.get_or_init(|| Regex::new(r#"<section[^>]*data-ano="(\d{4})"[^>]*>(.*?)</section>"#).ok()) }
¦ fn re_fonte() -> &'static Option<Regex> { static R: OnceLock<Option<Regex>> = OnceLock::new(); R.get_or_init(|| Regex::new(r#"<p[^>]*class="fonte"[^>]*>(.*?)</p>"#).ok()) }
¦ fn re_mes() -> &'static Option<Regex> { static R: OnceLock<Option<Regex>> = OnceLock::new(); R.get_or_init(|| Regex::new(r#"<div[^>]*class="mes"[^>]*>\s*<h3[^>]*>(.*?)</h3>(.*?)</div>"#).ok()) }
¦ fn re_li() -> &'static Option<Regex> { static R: OnceLock<Option<Regex>> = OnceLock::new(); R.get_or_init(|| Regex::new(r#"<li[^>]*>(.*?)</li>"#).ok()) }
¦ fn re_dia() -> &'static Option<Regex> { static R: OnceLock<Option<Regex>> = OnceLock::new(); R.get_or_init(|| Regex::new(r#"<span[^>]*class="dia"[^>]*>(.*?)<small[^>]*>(.*?)</small></span>"#).ok()) }
¦ fn re_desc() -> &'static Option<Regex> { static R: OnceLock<Option<Regex>> = OnceLock::new(); R.get_or_init(|| Regex::new(r#"<span[^>]*class="desc"[^>]*>(.*?)</span>"#).ok()) }
¦ fn re_tag() -> &'static Option<Regex> { static R: OnceLock<Option<Regex>> = OnceLock::new(); R.get_or_init(|| Regex::new(r"<[^>]*>").ok()) }
¦ fn re_ws() -> &'static Option<Regex> { static R: OnceLock<Option<Regex>> = OnceLock::new(); R.get_or_init(|| Regex::new(r"\s+").ok()) }
¦ fn mes_num(s: &str) -> Option<u32> {
¦ match crate::normas::sem_acento(s).trim() {
¦ "janeiro" => Some(1), "fevereiro" => Some(2), "marco" => Some(3), "abril" => Some(4),
¦ "maio" => Some(5), "junho" => Some(6), "julho" => Some(7), "agosto" => Some(8),
¦ "setembro" => Some(9), "outubro" => Some(10), "novembro" => Some(11), "dezembro" => Some(12),
¦ _ => None,¦ }
¦ }
¦ fn dia_semana(s: &str) -> Option<u32> {
¦ match crate::normas::sem_acento(s).trim() {
¦ "dom" => Some(0), "seg" => Some(1), "ter" => Some(2), "qua" => Some(3),
¦ "qui" => Some(4), "sex" => Some(5), "sab" | "sabado" => Some(6),
¦ _ => None,
¦ }
¦ }
¦ fn limpa(s: &str) -> String {
¦ let mut t = s.to_string();
¦ if let Some(r) = re_tag() { t = r.replace_all(&t, " ").into_owned(); }
¦ t = t.replace("&nbsp;", " ").replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#8211;", "–").replace("&#8212;", "—").replace("&#39;", "'").replace("&apos;", "'").replace("&#160;", " ");
¦ if let Some(r) = re_ws() { t = r.replace_all(&t, " ").into_owned(); }
¦ t.trim().to_string()
¦ }
¦ fn fonte_de(html: &str) -> String {
¦ if let Some(r) = re_fonte() {
¦ if let Some(c) = r.captures(html) {
¦ let t = limpa(c.get(1).map(|m| m.as_str()).unwrap_or(""));
¦ let corte = t.split(',').next().unwrap_or("").trim();
¦ if !corte.is_empty() { return format!("TJES, {}", corte); }
¦ }
¦ }
¦ "TJES".to_string()
¦ }
¦ fn parse_dia(s: &str) -> Option<(u32, Option<u32>)> {
¦ let t = crate::normas::sem_acento(s);
¦ let t = t.replace("º", "").replace("o", "");
¦ let partes: Vec<&str> = t.split(" a ").collect();
¦ let a: u32 = partes.get(0).map(|p| p.trim().parse().ok()).flatten()?;
¦ if partes.len() > 1 {
¦ let b: u32 = partes.get(1).map(|p| p.trim().parse().ok()).flatten()?;
¦ Some((a, Some(b)))
¦ } else { Some((a, None)) }
¦ }
¦ fn valida_dia(ano: i32, mes: u32, dia: u32, rotulo: &str) -> Result<NaiveDate, String> {
¦ let d = NaiveDate::from_ymd_opt(ano, mes, dia).ok_or_else(|| format!("data inexistente: {dia}/{mes}/{ano}"))?;
¦ let esperado = d.weekday().num_days_from_monday() as u32;
¦ let esperado = if esperado == 6 { 0 } else { esperado + 1 };
¦ let rotulo = rotulo.trim();¦ let primeiro = rotulo.split(" a ").next().unwrap_or(rotulo);
¦ let esperado_rot = dia_semana(primeiro).ok_or_else(|| format!("dia da semana desconhecido: {primeiro}"))?;
¦ if esperado_rot!= esperado { return Err(format!("dia da semana nao confere: {dia}/{mes}/{ano}")); }
¦ Ok(d)¦ }
¦ fn valida_periodo(ano: i32, mes: u32, ini: u32, fim: u32, rotulo: &str) -> Result<(NaiveDate, NaiveDate), String> {
¦ let d1 = NaiveDate::from_ymd_opt(ano, mes, ini).ok_or_else(|| format!("data inexistente: {ini}/{mes}/{ano}"))?;
¦ let d2 = NaiveDate::from_ymd_opt(ano, mes, fim).ok_or_else(|| format!("data inexistente: {fim}/{mes}/{ano}"))?;
¦ let rotulos: Vec<&str> = rotulo.split(" a ").collect();
¦ let r1 = rotulos.get(0).map(|s| s.trim()).unwrap_or("");
¦ let r2 = rotulos.get(1).map(|s| s.trim()).unwrap_or("");
¦ let esp1 = if d1.weekday().num_days_from_monday() == 6 { 0 } else { d1.weekday().num_days_from_monday() + 1 };
¦ let esp2 = if d2.weekday().num_days_from_monday() == 6 { 0 } else { d2.weekday().num_days_from_monday() + 1 };
¦ if dia_semana(r1).ok_or_else(|| format!("dia da semana desconhecido: {r1}"))?!= esp1 { return Err(format!("dia da semana nao confere: {ini}/{mes}/{ano}")); }
¦ if dia_semana(r2).ok_or_else(|| format!("dia da semana desconhecido: {r2}"))?!= esp2 { return Err(format!("dia da semana nao confere: {fim}/{mes}/{ano}")); }
¦ Ok((d1, d2))
¦ }
¦ fn processa_li(ano: i32, mes: u32, li: &str, fonte: &str, out: &mut Vec<Dia>) -> Result<(), String> {
¦ let Some(rd) = re_dia() else { return Ok(()); };
¦ let Some(cd) = rd.captures(li) else { return Ok(()); };
¦ let dia_txt = cd.get(1).map(|m| m.as_str()).unwrap_or("");
¦ let rotulo = cd.get(2).map(|m| m.as_str()).unwrap_or("");
¦ let Some((ini, fim)) = parse_dia(dia_txt) else { return Err(format!("dia invalido: {dia_txt}")); };
¦ let Some(rdesc) = re_desc() else { return Ok(()); };
¦ let Some(cdesc) = rdesc.captures(li) else { return Ok(()); };
¦ let desc_html = cdesc.get(1).map(|m| m.as_str()).unwrap_or("");
¦ let tipo = if desc_html.contains("et pf") { Tipo::Facultativo } else { Tipo::Feriado };
¦ let alcance = if desc_html.contains("et vix") { "vitoria" } else { "todos" };
¦ let motivo = limpa(&desc_html).replace('|', " ");
¦ if motivo.to_lowercase().starts_with("recesso") { return Ok(()); }
¦ if let Some(f) = fim {
¦ let (d1, d2) = valida_periodo(ano, mes, ini, f, rotulo)?;
¦ let mut d = d1;
¦ while d <= d2 {
¦ out.push(Dia { data: d, tipo, motivo: motivo.clone(), alcance: alcance.to_string(), fonte: fonte.to_string() });
¦ d = d.succ_opt().ok_or_else(|| "data invalida".to_string())?;
¦ }
¦ } else {
¦ let d = valida_dia(ano, mes, ini, rotulo)?;
¦ out.push(Dia { data: d, tipo, motivo, alcance: alcance.to_string(), fonte: fonte.to_string() });
¦ }
¦ Ok(())
¦ }
¦ pub fn ler_pagina(html: &str) -> Result<Vec<Dia>, String> {
¦ let Some(rsec) = re_sec() else { return Err("pagina sem sections".to_string()); };
¦ let mut out: Vec<Dia> = Vec::new();
¦ let mut achou = false;
¦ for c in rsec.captures_iter(html) {
¦ achou = true;
¦ let ano: i32 = c.get(1).map(|m| m.as_str().parse().ok()).flatten().ok_or_else(|| "ano invalido".to_string())?;¦ let corpo = c.get(2).map(|m| m.as_str()).unwrap_or("");
¦ let fonte = fonte_de(corpo);
¦ let Some(rm) = re_mes() else { continue; };
¦ for cm in rm.captures_iter(corpo) {
¦ let nome = cm.get(1).map(|m| m.as_str()).unwrap_or("");
¦ let mes = mes_num(nome).ok_or_else(|| format!("mes desconhecido: {nome}"))?;
¦ let bloco = cm.get(2).map(|m| m.as_str()).unwrap_or("");
¦ let Some(rli) = re_li() else { continue; };
¦ for cli in rli.captures_iter(bloco) {
¦ let li = cli.get(1).map(|m| m.as_str()).unwrap_or("");
¦ processa_li(ano, mes, li, &fonte, &mut out)?;
¦ }
¦ }
¦ }
¦ if !achou { return Err("nenhuma section com data-ano".to_string()); }
¦ if out.len() < 8 { return Err(format!("poucos dias: {}", out.len())); }
¦ Ok(out)
¦ }
¦ #[cfg(test)]
¦ mod tests {
¦ use super::*;
¦ fn html_teste() -> String {
¦ let dias = [
¦ ("1", "qua", "Confraternizacao Universal"),¦ ("2", "qui", "Feriado"),
¦ ("3", "sex", "Feriado"),
¦ ("4", "sab", "Feriado"),
¦ ("5", "dom", "Feriado"),
¦ ("6", "seg", "Feriado"),
¦ ("7", "ter", "Feriado"),
¦ ("8", "qua", "Feriado"),
¦ ];
¦ let mut lis = String::new();
¦ for (d, w, desc) in dias {
¦ lis.push_str(&format!(r#"<li><span class="dia">{d}<small>{w}</small></span><span class="desc">{desc}</span></li>"#));
¦ }
¦ format!(r#"<section class="vigente" data-ano="2026"><h2>Feriados de 2026</h2><p class="fonte">Ato Normativo nº 176/2026, publicado no e-Diario em 30/09/2026</p><div class="meses"><div class="mes"><h3>Janeiro</h3><ul>{lis}</ul></div></div></section>"#)¦ }
¦ #[test]
¦ fn le_pagina_valida() {
¦ let v = ler_pagina(&html_teste()).unwrap();
¦ assert_eq!(v.len(), 8);
¦ assert_eq!(v[0].tipo, Tipo::Feriado);
¦ assert_eq!(v[0].fonte, "TJES, Ato Normativo nº 176/2026");¦ }
¦ #[test]
¦ fn erro_dia_semana() {
¦ let h = html_teste().replace("<small>qua</small>", "<small>seg</small>");
¦ assert!(ler_pagina(&h).is_err());
¦ }
¦ #[test]
¦ fn erro_sem_section() {
¦ assert!(ler_pagina("<html><body>sem nada</body></html>").is_err());
¦ }
¦ }
¦ // FIM