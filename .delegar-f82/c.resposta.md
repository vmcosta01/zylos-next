¦ // F82.1: prazo escrito no teor, com terceiro e audiências.
¦ #[derive(Debug, Clone, PartialEq, Eq)]
¦ /// Um vencimento estimado e de onde ele saiu.
¦ pub struct Conta {
¦     pub vencimento: NaiveDate,
¦     pub como: String,
¦     pub escrito: bool,
¦     pub terceiro: Option<String>,
¦ }
¦ 
¦ fn aviso_regime(r: Regime, houve_corridos: bool) -> Option<String> {
¦ let (nome, corridos) = match r {
¦ Regime::Comum => return None,
¦ Regime::Juizado => ("juizado", false),
¦ Regime::Trabalhista => ("a Justiça do Trabalho", false),
¦ Regime::Eleitoral => ("a Justiça Eleitoral", true),
¦ Regime::Penal => ("processo penal ou da infância", true),
¦ };
¦  let conta = if corridos && houve_corridos {
¦ "; contei em dias corridos"
¦ } else {
¦ ""
¦ };
¦ Some(format!(
¦ "{nome} não segue os prazos do CPC: só mostro prazo que esteja escrito no teor{conta}"
¦ ))
¦ }
¦ 
¦ fn texto_unidade(u: Unidade) -> &'static str {
¦ match u {
¦ Unidade::DiasUteis => "dias úteis",
¦ Unidade::DiasCorridos => "dias corridos",
¦ Unidade::Horas => "horas",
¦  Unidade::Ate(_) => "data",
¦ }
¦ }
¦ ¦ fn conta_escrita(e: &Escrito, datas: &Datas, cal: &Calendario, corridos: bool) -> Option<Conta> {
¦ if e.quantidade == 0 && !matches!(e.unidade, Unidade::Ate(_)) {
¦  return None;
¦ }
¦ let unidade = if corridos &&!e.uteis && matches!(e.unidade, Unidade::DiasUteis) {
¦  Unidade::DiasCorridos
¦ } else {
¦ e.unidade
¦ };
¦ let mais = |d: NaiveDate, n: u32| {
¦ let d = d.checked_add_signed(Duration::days(i64::from(n)))?;
¦ Some(if cal.util(d) { d } else { cal.proximo_util(d) })
¦ };
¦ let vencimento = match unidade {
¦ Unidade::DiasUteis => cal.vencimento(datas.inicio_prazo, e.quantidade),
¦ Unidade::DiasCorridos => mais(datas.inicio_prazo, e.quantidade - 1)?,
¦ // Da publicação, sem a hora: 48 horas são dois dias corridos.
¦ Unidade::Horas => mais(datas.publicacao, e.quantidade / 24)?,
¦ // Data que já passou é de outro assunto ("valores pagos até...").
¦ Unidade::Ate(d) if d < datas.publicacao => return None,
¦  Unidade::Ate(d) => d,
¦ };
¦ let mut como = match unidade {
¦ Unidade::Ate(_) => format!("data escrita no teor: «{}»", e.trecho),
¦ _ => format!(
¦ "{} {}, prazo escrito no teor: «{}»",
¦  e.quantidade,
¦ texto_unidade(unidade),
¦ e.trecho
¦ ),
¦ };
¦ if let Some(t) = &e.terceiro {
¦ como.push_str(&format!(", dado a: {t}"));
¦ }
¦ Some(Conta {
¦ vencimento,
¦ como,
¦ escrito: true,
¦ terceiro: e.terceiro.clone(),
¦ })
¦ }
¦ 
¦ fn conta_legal(p: &PrazoLegal, datas: &Datas, cal: &Calendario) -> Conta {
¦ let vencimento = cal.vencimento(datas.inicio_prazo, p.dias);
¦ let como = if p.residual {
¦ format!(
¦ "{} dias úteis, {}, regra geral quando o juiz não fixa prazo ({})",
¦  p.dias, p.peca, p.artigo
¦ )
¦ } else {
¦ format!(
¦ "{} dias úteis, {}, prazo da lei ({})",
¦ p.dias, p.peca, p.artigo
¦ )
¦ };
¦ Conta {
¦ vencimento,
¦  como,
¦ escrito: false,
¦  terceiro: None,
¦ }
¦ }
¦ 
¦ fn tem_recesso(cal: &Calendario, inicio: NaiveDate, fim: NaiveDate) -> bool {
¦ let mut d = inicio;
¦ while d <= fim {
¦ if matches!(cal.sem_expediente(d), Some(SemExpediente::Recesso)) {
¦ return true;
¦ }
¦ match d.checked_add_signed(Duration::days(1)) {
¦  Some(n) => d = n,
¦ None => return false,
¦  }
¦ }¦ false
¦ }
¦ 
¦ fn avisos_audiencias(limpo: &str, datas: &Datas) -> Vec<String> {
¦ let mut avisos = Vec::new();
¦ for (data, hora, trecho) in prazo_escrito::audiencias(limpo) {
¦ if data < datas.publicacao {
¦  continue;
¦ }
¦  let hora = match hora {
¦ Some(h) => format!(" às {h}"),
¦  None => String::new(),
¦ };
¦  avisos.push(format!(
¦  "audiência marcada para {} {hora}: «{trecho}»",
¦    data.format("%d/%m/%Y")¦ ));
¦ }
¦ avisos
¦ }
¦ 
¦ fn avisos_terceiro(contas: &[Conta]) -> Vec<String> {
¦ let mut avisos = Vec::new();
¦ let tem_parte = contas.iter().any(|c| c.terceiro.is_none());
¦  let mut vistos: Vec<&str> = Vec::new();
¦ for c in contas.iter().filter(|c| c.terceiro.is_some()) {
¦ let t = match c.terceiro.as_deref() {
¦  Some(t) => t,
¦  None => continue,
¦  };
¦ if vistos.contains(&t) {
¦  continue;
¦ }¦ vistos.push(t);
¦ if tem_parte {
¦  avisos.push(format!(
¦  "o prazo dado a {t} aparece por último; se você defende quem recebeu essa ordem, ele é o seu"
¦ ));
¦ } else {
¦ avisos.push(format!(
¦ "o único prazo escrito foi dado a {t}; confira se há algum para a sua parte"
¦  ));
¦ }
¦  }
¦ avisos
¦ }
¦ 
¦ fn ordenar_e_unir(contas: Vec<Conta>) -> Vec<Conta> {
¦ let mut parte: Vec<Conta> = Vec::new();
¦ let mut terceiro: Vec<Conta> = Vec::new();
¦ for c in contas {
¦ if c.terceiro.is_some() {
¦ terceiro.push(c);
¦ } else {
¦ parte.push(c);
¦ }
¦ }
¦  parte.sort_by_key(|c| c.vencimento);
¦ terceiro.sort_by_key(|c| c.vencimento);
¦ let mut unidas: Vec<Conta> = Vec::new();
¦ for grupo in [parte, terceiro] {
¦ for c in grupo {
¦  match unidas.last_mut() {
¦  Some(u) if u.vencimento == c.vencimento && u.terceiro.is_some() == c.terceiro.is_some() => {
¦  u.como.push_str(" · também ");
¦ u.como.push_str(&c.como);¦ u.escrito |= c.escrito;
¦ }
¦ _ => unidas.push(c),
¦  }
¦ }
¦  }
¦ unidas
¦ }
¦ 
¦ /// Os vencimentos estimados de uma intimação.
¦ pub fn calcular(o: &Origem<'_>, datas: &Datas, cal: &Calendario) -> Prazo {
¦  let limpo = limpar(o.texto);
¦ if limpo.trim().is_empty() {
¦ return Prazo::default();
¦ }
¦ let fr = frases(&limpo);¦ let ord = ordem(&fr, o.classe);
¦ let esc = achar(&limpo);
¦ let reg = regime(o.tribunal, o.orgao, o.classe);
¦ let corridos = matches!(reg, Regime::Penal | Regime::Eleitoral);
¦ let pode_penal = pode_ser_penal(o.orgao, o.classe);
¦ let mut contas: Vec<Conta> = Vec::new();
¦ let mut houve_corridos = false;
¦ for e in &esc {
¦ if let Some(c) = conta_escrita(e, datas, cal, corridos) {
¦  if matches!(e.unidade, Unidade::DiasUteis) && corridos && !e.uteis {
¦ houve_corridos = true;
¦ }
¦  contas.push(c);
¦ }
¦ if pode_penal && !corridos && !e.uteis && matches!(e.unidade, Unidade::DiasUteis) {
¦ if let Some(c) = conta_escrita(e, datas, cal, true) {
¦  houve_corridos = true;
¦ contas.push(c);
¦ }
¦  }
¦ }
¦ if reg == Regime::Comum {
¦   let tem_escrito_na_frase = esc.iter().any(|e| Some(e.frase) == ord.frase);
¦  for p in &ord.legais {
¦ if p.residual && tem_escrito_na_frase {
¦ continue;
¦ }
¦  contas.push(conta_legal(p, datas, cal));
¦  }
¦ }
¦ let unidas = ordenar_e_unir(contas);
¦ let mut avisos = avisos_audiencias(&limpo, datas);
¦ let n_parte = unidas.iter().filter(|c| c.terceiro.is_none()).count();
¦ if n_parte > 1 {
¦   avisos.push("há mais de um prazo possível; o de cima é o mais cedo. Resolve lendo o inteiro teor: qual ato é seu e qual prazo o juiz fixou".to_string());
¦ }
¦ avisos.extend(avisos_terceiro(&unidas));
¦ if let Some(n) = ord.nota {
¦ avisos.push(n.to_string());
¦ }
¦ if let Some(t) = outro_comeco(&limpo) {
¦ avisos.push(format!(
¦ "o teor diz outro começo de prazo («{}»); as datas acima contam da publicação",
¦ t
¦ ));
¦ }
¦ avisos.extend(aviso_regime(reg, houve_corridos));
¦ if unidas
¦ .iter()
¦ .any(|c| tem_recesso(cal, datas.disponibilizacao, c.vencimento))
¦ {
¦  avisos.push("a conta pulou o recesso (20/12 a 20/01); em caso urgente o prazo pode correr nele (arts. 214 e 215 do CPC)".to_string());
¦ }
¦ Prazo {
¦ peca: ord.peca,
¦  contas: unidas,¦  avisos,
¦ }
¦ }
¦ // FIM