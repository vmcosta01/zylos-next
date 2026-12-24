¦ // Palavras de crime no órgão ou na classe.
¦ const CRIME: &[&str] = &["penal", "criminal", "crime", "violencia domestica"];
¦ // Classes que são sempre penais.
¦ const CLASSE_PENAL: &[&str] = &[
¦     "habeas corpus",
¦     "inquerito policial",
¦     "ato infracional",
¦     "socioeducativa",
¦     "infancia",
¦     "prisao em flagrante",
¦ "flagrante",
¦ "prisao preventiva",
¦ "prisao temporaria",
¦ "liberdade provisoria",
¦ "termo circunstanciado",
¦  "execucao da pena",
¦  "medidas protetivas",
¦ ];
¦ fn tem(f: &str, ps: &[&str]) -> bool {
¦ ps.iter().any(|p| f.contains(p))¦ }
¦ fn tem_crime(s: &str) -> bool {
¦ tem(s, CRIME) && !s.contains("nao criminal")¦ }
¦ /// Classe civil: decide antes do órgão.
¦ pub fn classe_civil(c: &str) -> bool {
¦ tem(
¦ c,
¦  &[
¦ "civel",
¦ "fazenda publica",
¦ "procedimento comum",
¦  "cumprimento de sentenca",
¦ "execucao fiscal",
¦  "titulo extrajudicial",
¦ "monitoria",
¦ "mandado de seguranca",
¦ "alimentos",¦ "divorcio",
¦  "inventario",
¦ "usucapiao",
¦  "despejo",
¦  "embargos de terceiro",
¦ "busca e apreensao em alienacao",
¦ ],
¦ )
¦ }
¦ /// O ramo do processo, pelo tribunal, pela classe e pelo órgão.
¦ pub fn regime(tribunal: &str, orgao: &str, classe: &str) -> Regime {
¦ let t = sem_acento(tribunal);
¦ let o = sem_acento(orgao);
¦ let c = sem_acento(classe);
¦ if t.starts_with("trt") || t.starts_with("tst") {
¦ return Regime::Trabalhista;
¦ }
¦ if t.starts_with("tre") || t == "tse" {
¦ return Regime::Eleitoral;
¦ }
¦ // A classe decide primeiro.¦ if tem(&c, CLASSE_PENAL) || tem_crime(&c) {
¦ return Regime::Penal;
¦ }
¦ if classe_civil(&c) {
¦ // Órgão nunca torna o caso penal.
¦ } else if tem_crime(&o) && !o.contains("civel") && !o.contains("fazenda publica") {
¦ return Regime::Penal;
¦ }
¦ if o.contains("juizado")
¦ || c.contains("juizado")
¦ || o.contains("turma recursal")
¦ || c.contains("turma recursal")
¦ {
¦ return Regime::Juizado;
¦ }
¦  Regime::Comum
¦ }
¦ /// Órgão com palavra de crime e classe nem civil nem penal.
¦ pub fn pode_ser_penal(orgao: &str, classe: &str) -> bool {
¦ let o = sem_acento(orgao);
¦ let c = sem_acento(classe);
¦ tem_crime(&o) && !classe_civil(&c) &&!tem(&c, CLASSE_PENAL) &&!tem_crime(&c)
¦ }
¦ #[cfg(test)]
¦ mod tests_regime {
¦ use super::*;
¦  #[test]
¦ fn juizado_fazenda() {
¦ assert_eq!(
¦ regime("", "Juizado Especial Criminal e Fazenda Pública", "Procedimento do Juizado Especial da Fazenda Pública"),
¦  Regime::Juizado
¦ );
¦ }
¦ #[test]
¦  fn vara_criminal_sem_classe() {
¦ assert_eq!(regime("", "Vara Criminal", ""), Regime::Penal);
¦ }
¦ #[test]
¦  fn vara_criminal_classe_civil() {
¦ assert_eq!(regime("", "Vara Criminal", "Cumprimento de Sentença"), Regime::Comum);
¦ }
¦ #[test]
¦ fn plantao_flagrante() {
¦ assert_eq!(regime("", "Plantão", "Auto de Prisão em Flagrante"), Regime::Penal);
¦ }
¦  #[test]
¦ fn vara_criminal_fazenda() {
¦  assert_ne!(regime("", "Vara Criminal e Fazenda Pública", ""), Regime::Penal);
¦  assert!(pode_ser_penal("Vara Criminal e Fazenda Pública", ""));
¦ }
¦ }
¦ // FIM