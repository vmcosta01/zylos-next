=== BUSCAR crates/zylos-juridico/src/ordem_teor.rs
/// Palavras de crime no órgão ou na classe.
const CRIME: &[&str] = &["penal", "criminal", "crime", "violencia domestica"];
=== TROCAR
/// Palavras de crime no órgão ou na classe.
const CRIME: &[&str] = &["penal", "criminal", "crime", "violencia domestica"];
/// Classesque são sempre penais.
const CLASSE_PENAL: &[&str] = &[ "habeas corpus", "inquerito policial", "ato infracional", "socioeducativa", "infancia", "flagrante", "prisao preventiva", "prisao temporaria",  "liberdade provisoria", "termo circunstanciado", "execucao da pena", "medidas protetivas",
];
=== FIM

=== BUSCAR crates/zylos-juridico/src/ordem_teor.rs
fn tem_crime(s: &str) -> bool { tem(s, CRIME) && !s.contains("nao criminal")
}
=== TROCAR
fn tem_crime(s: &str) -> bool {
 tem(s, CRIME) &&!s.contains("nao criminal")
}
=== FIM

=== BUSCAR crates/zylos-juridico/src/ordem_teor.rs
/// Classe civil: decide antes do órgão.
fn classe_civil(c: &str) -> bool {
 tem(
 c,  &[ "civel", "fazenda publica",  "procedimento comum",   "cumprimento de sentenca",
 "execucao fiscal",  "titulo extrajudicial", "monitoria",  "mandado de seguranca", "alimentos", "divorcio", "inventario", "usucapiao", "despejo",  "embargos de terceiro",  "busca e apreensao em alienacao", ],
 )
}
=== TROCAR
/// Classe civil: decide antes do órgão.
fn classe_civil(c: &str) -> bool { tem(
 c,
 &[ "civel",
 "fazenda publica", "procedimento comum",
 "cumprimento de sentenca", "execucao fiscal",
 "titulo extrajudicial", "monitoria", "mandado de seguranca",
 "alimentos", "divorcio", "inventario",
 "usucapiao", "despejo",
 "embargos de terceiro", "busca e apreensao em alienacao", ],  )
}
=== FIM

=== BUSCAR crates/zylos-juridico/src/ordem_teor.rs
 // A classe decide primeiro.
 if tem(&c, CLASSE_PENAL) || tem_crime(&c) {
 return Regime::Penal;
 } // O órgão que também julga matéria civil não diz qual é o caso ([`pode_ser_penal`]).
 if tem_crime(&o) && !classe_civil(&c) &&!tem(&o, &["civel", "fazenda publica"]) { return Regime::Penal; }
=== TROCAR
 // A classe decide primeiro.
 if tem(&c, CLASSE_PENAL) || tem_crime(&c) { return Regime::Penal;
 }
 // O órgão que também julga matéria civil não diz qual é o caso ([`pode_ser_penal`]).
 if tem_crime(&o) && !classe_civil(&c) &&!tem(&o, &["civel", "fazenda publica"]) {
 return Regime::Penal;
 }
=== FIM

=== BUSCAR crates/zylos-juridico/src/ordem_teor.rs
/// Órgão com palavra de crime e classe nem civil nem penal.
pub fn pode_ser_penal(orgao: &str, classe: &str) -> bool { let o = sem_acento(orgao); let c = sem_acento(classe); tem_crime(&o) && !classe_civil(&c) &&!tem(&c, CLASSE_PENAL) &&!tem_crime(&c)
}
=== TROCAR
/// Órgão com palavra de crime e classe nem civil nem penal.
pub fn pode_ser_penal(orgao: &str, classe: &str) -> bool {
 let o = sem_acento(orgao); let c = sem_acento(classe); tem_crime(&o) &&!classe_civil(&c) &&!tem(&c, CLASSE_PENAL) && !tem_crime(&c)
}
=== FIM