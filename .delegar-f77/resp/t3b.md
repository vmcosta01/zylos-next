_decisor::sombra::ativa() {
¦ ········zylos_decisor::sombra::observar(caso_para_sombra(s, resultado), resultado.nome());
¦ ····}
¦ ····resultado
¦ }
¦
¦ /// Monta o caso de sombra da triagem de PRs, sem o texto do PR.
¦ fn caso_para_sombra(s: &Situacao, escolha: Precisa) -> zylos_decisor::Caso {
¦ ·····use zylos_decisor::{Caso, Opcao,Ponto};
¦ ·····let opcoes: Vec<Opcao> = [
¦ ·········(Precisa::CiVermelho, "CI vermelho"),
¦ ·········(Precisa::Conflito, "conflito"),
¦ ·········(Precisa::RevisaoPendente, "revisão pendente"),
¦ ·········(Precisa::EsperandoSim, "esperando o sim"),
¦ ·········(Precisa::CiRodando, "CI rodando"),
¦ ·········(Precisa::ProntoParaFila, "pronto para a fila"),
¦ ·········(Precisa::Rascunho, "rascunho"),
¦ ·····]¦ ·····.iter()
¦ ·····.map(|(p, descricao)| Opcao {
¦ ·········id: p.nome().to_string(),
¦ ·········descricao: (*descricao).to_string(),
¦ ·····})
¦ ·····.collect();
¦ ·····let estados: Vec<&str> = s
¦ ·········.checks
¦ ·········.iter()
¦ ·········.map(|c| format!("{:?}", c.estado).leak())
¦ ·········.collect();
¦ ·····let estado = format!(
¦ ·········"pr #{}; rascunho: {}; conflito: {}; revisao_pendente: {}; tem_sim: {}; checks: {}",
¦ ·········s.pr.numero,
¦ ·········s.pr.rascunho,
¦ ·········s.conflito,
¦ ·········s.revisao_pendente,
¦ ·········s.tem_sim,
¦ ·········estados.join(", ")
¦ ·····)
¦ ·····.chars()
¦ ·····.take(2000)
¦ ·····.collect();
¦ ·····Caso {
¦ ·········id: format!("triagem-prs-{}", s.pr.numero),
¦ ·········ponto: Ponto::TriagemPrs,
¦ ·········estado,
¦ ·········opcoes,
¦ ·····}
¦ }
¦ >>>TROCAR
¦
¦ === BUSCAR/TROCAR crates/zylos-prs/src/triagem.rs ===
¦ <<<BUSCAR
¦ #[cfg(test)]
¦ mod tests {
¦ ····use super::*;
¦
¦ ····fn pr(numero: u64, titulo: &str, criado: &str) -> Pr {
¦ ===
¦ #[cfg(test)]
¦ mod tests {
¦ ····use super::*;
¦
¦ ····#[test]
¦ ····fn caso_para_sombra_triagem_prs_e_valido() {
¦ ········let s = situacao(pr(42, "titulo", "2026-12-01"), vec![], false, &Estado::default(), false);
¦ ········let escolha = classificar(&s);
¦ ········let caso = caso_para_sombra(&s, escolha);
¦ ········assert!(caso.validar().is_ok());
¦ ········assert!(caso.opcoes.iter().any(|o| o.id == escolha.nome()));
¦ ········assert!(caso.estado.contains("42"));
¦ ········assert!(!caso.estado.contains("titulo"));
¦ ····}
¦
¦ ····fn pr(numero: u64, titulo: &str, criado: &str) -> Pr {
¦ >>>TROCAR
¦
¦ === BUSCAR/TROCAR crates/zylos-risco-comando/src/lib.rs ===
¦ <<<BUSCAR
¦ pub fn avaliar(command: &str, ctx: &ContextoRisco) -> Avaliacao {
¦ ····let mut achados = Vec::new();
¦ ····// Keep the trusted context for literal protected paths, but never approve
¦ ····// commands whose own assignments can invalidate known-variable expansion.
¦ ····if ["HOME=", "USERPROFILE=", "ZYLOS_RASCUNHO="]
¦ ········.iter()
¦ ········.any(|v| command.contains(v))
¦ ····{
¦ ········achados.push(Achado {
¦ ············nivel: RaioDeExplosao::Confirmar,
¦ ············motivo: "o comando muda uma variável de caminho usada na avaliação de risco".into(),
¦ ············alvo: None,
¦ ········});
¦ ····}
¦
¦ ····// Comando do Windows (`cmd`, PowerShell, `C:\...`): a barra invertida é separador de
¦ ····// caminho, não escape. Vira `/` para o tokenizador não comer.
¦ ····let windows;
¦ ····let command = if parece_windows(command) {
¦ ········windows = command.replace('\\', "/");
¦ ········windows.as_str()
¦ ····} else {
¦ ········command
¦ ····};
¦ ····// 54.4: `bash <(curl...)` e `bash < <(curl...)`: o script vem da saída de outro comando.¦ ····static SUBST: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
¦ ····let subst = SUBST.get_or_init(|| {
¦ ········regex::Regex::new(
¦ ············r"(?:^|[\s;&|(])(?:sh|bash|zsh|dash|ksh|fish|source|\.)(?:\s+-\S+)*\s+(?:<\s*)?<\\(",¦ ········)
¦ ········.expect("regex do <(")
¦ ····});
¦ ····if subst.is_match(command) {
¦ ········achados.push(Achado {
¦ ············nivel: RaioDeExplosao::Confirmar,
¦ ············motivo: "o shell roda um script que sai de outro comando (`<(...)`), que não dá para conferir antes".into(),
¦ ············alvo: None,
¦ ········});
¦ ····}
¦
¦ ····// 54.4: `$IFS` esconde espaços. Marca e avalia também a versão revelada (que não tem
¦ ····// mais `IFS`, então a recursão para).
¦ ····if let Some(revelado) = revelar_ifs(command) {
¦ ········achados.push(Achado {
¦ ············nivel: RaioDeExplosao::Confirmar,
¦ ············motivo: "o comando usa `$IFS` para esconder espaços (disfarce)".into(),
¦ ············alvo: None,
¦ ········});
¦ ········for finding in avaliar(&revelado, ctx).achados {
¦ ············if!achados.contains(&finding) {
¦ ················achados.push(finding);¦ ············}
¦ ········}
¦ ····}
¦
¦ ····// `cd / && rm -rf *`: depois do `cd`, o relativo é relativo à pasta nova.
¦ ····let mut atual = ctx.clone();
¦ ····for segment in tokenize::split_segments(command) {
¦ ········if let Some(destino) = destino_do_cd(&segment, &atual) {
¦ ············atual.pasta_atual = Some(destino);
¦ ············continue;
¦ ········}
¦ ········assess_segment(&segment, &atual, &mut achados);¦ ····}
¦
¦ ····// `"$(...)"`, backticks and unquoted heredoc bodies run commands the
¦ ····// word tokenizer flattens into literals (#1753). Each body is strictly
¦ ····// shorter than its parent, so the recursion terminates.
¦ ····for source in tokenize::embedded_substitutions(command) {
¦ ········for finding in avaliar(&source, ctx).achados {
¦ ············if !achados.contains(&finding) {
¦ ················achados.push(finding);¦ ············}
¦ ········}
¦ ····}
¦
¦ ····if achados.is_empty() {
¦ ········return Avaliacao::segura();¦ ····}
¦ ····Avaliacao::from_findings(achados)
¦ }
¦ ===
¦ pub fn avaliar(command: &str, ctx: &ContextoRisco) -> Avaliacao {
¦ ····let mut achados = Vec::new();
¦ ····// Keep the trusted context for literal protected paths, but never approve
¦ ····// commands whose own assignments can invalidate known-variable expansion.
¦ ····if ["HOME=", "USERPROFILE=", "ZYLOS_RASCUNHO="]
¦ ········.iter()
¦ ········.any(|v| command.contains(v))
¦ ····{
¦ ········achados.push(Achado {
¦ ············nivel: RaioDeExplosao::Confirmar,
¦ ············motivo: "o comando muda uma variável de caminho usada na avaliação de risco".into(),
¦ ············alvo: None,
¦ ········});
¦ ····}
¦
¦ ····// Comando do Windows (`cmd`, PowerShell, `C:\...`): a barra invertida é separador de
¦ ····// caminho, não escape. Vira `/` para o tokenizador não comer.
¦ ····let windows;
¦ ····let command = if parece_windows(command) {
¦ ········windows = command.replace('\\', "/");
¦ ········windows.as_str()
¦ ····} else {
¦ ········command
¦ ····};
¦ ····// 54.4: `bash <(curl...)` e `bash < <(curl ...)`: o script vem da saída de outro comando.
¦ ····static SUBST: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
¦ ····let subst = SUBST.get_or_init(|| {
¦ ········regex::Regex::new(
¦ ············r"(?:^|[\s;&|(])(?:sh|bash|zsh|dash|ksh|fish|source|\.)(?:\s+-\S+)*\s+(?:<\s*)?<\\(",
¦ ········)
¦ ········.expect("regex do <(")
¦ ····});
¦ ····if subst.is_match(command) {
¦ ········achados.push(Achado {
¦ ············nivel: RaioDeExplosao::Confirmar,
¦ ············motivo: "o shell roda um script que sai de outro comando (`<(...)`), que não dá para conferir antes".into(),
¦ ············alvo: None,
¦ ········});
¦ ····}
¦
¦ ····// 54.4: `$IFS` esconde espaços. Marca e avalia também a versão revelada (que não tem
¦ ····// mais `IFS`, então a recursão para).
¦ ····if let Some(revelado) = revelar_ifs(command) {
¦ ········achados.push(Achado {
¦ ············nivel: RaioDeExplosao::Confirmar,
¦ ············motivo: "o comando usa `$IFS` para esconder espaços (disfarce)".into(),
¦ ············alvo: None,
¦ ········});
¦ ········for finding in avaliar(&revelado, ctx).achados {
¦ ············if !achados.contains(&finding) {
¦ ················achados.push(finding);
¦ ············}
¦ ········}
¦ ····}
¦
¦ ····// `cd / && rm -rf *`: depois do `cd`, o relativo é relativo à pasta nova.
¦ ····let mut atual = ctx.clone();
¦ ····for segment in tokenize::split_segments(command) {
¦ ········if let Some(destino) = destino_do_cd(&segment, &atual) {
¦ ············atual.pasta_atual = Some(destino);
¦ ············continue;
¦ ········}
¦ ········assess_segment(&segment, &atual, &mut achados);
¦ ····}
¦
¦ ····// `"$(...)"`, backticks and unquoted heredoc bodies run commands the
¦ ····// word tokenizer flattens into literals (#1753). Each body is strictly
¦ ····// shorter than its parent, so the recursion terminates.
¦ ····for source in tokenize::embedded_substitutions(command) {
¦ ········for finding in avaliar(&source, ctx).achados {
¦ ············if !achados.contains(&finding) {
¦ ················achados.push(finding);
¦ ············}
¦ ········}
¦ ····}
¦
¦ ····let avaliacao = if achados.is_empty() {
¦ ········Avaliacao::segura()
¦ ····} else {
¦ ········Avaliacao::from_findings(achados)
¦ ····};
¦ ····if zylos_decisor::sombra::ativa() {
¦ ········zylos_decisor::sombra::observar(¦ ············caso_para_sombra(command, &avaliacao),¦ ············avaliacao.nivel.nome(),
¦ ········);¦ ····}¦ ····avaliacao
¦ }
¦
¦ /// Monta o caso de sombra do risco de comando: só opinião, sem o comando inteiro.
¦ fn caso_para_sombra(command: &str, avaliacao: &Avaliacao) -> zylos_decisor::Caso {
¦ ·····use zylos_decisor::{Caso, Opcao, Ponto};
¦ ·····let opcoes: Vec<Opcao> = [
¦ ·········(RaioDeExplosao::Seguro, "seguro"),
¦ ·········(RaioDeExplosao::Baixo, "baixo"),
¦ ·········(RaioDeExplosao::Confirmar, "confirmar"),
¦ ·········(RaioDeExplosao::Catastrofico, "catastrofico"),
¦ ·····]
¦ ·····.iter()
¦ ·····.map(|(r, descricao)| Opcao {
¦ ·········id: r.nome().to_string(),
¦ ·········descricao: (*descricao).to_string(),
¦ ·····})
¦ ·····.collect();
¦ ·····let programa = command.split_whitespace().next().unwrap_or("");
¦ ·····let partes = command.split_whitespace().count();
¦ ·····let achados: Vec<String> = avaliacao¦ ·········.achados
¦ ·········.iter()
¦ ·········.map(|a| format!("{}: {}", a.nivel.nome(), a.motivo))
¦ ·········.collect();
¦ ·····let estado = format!(
¦ ·········"programa: {}; partes: {}; achados: {}",
¦ ·········programa,
¦ ·········partes,
¦ ·········achados.join("; ")
¦ ·····)¦ ·····.chars()
¦ ·····.take(2000)
¦ ·····.collect();
¦ ·····Caso {
¦ ·········id: format!("risco-comando-{}", CONTADOR_RISCO.fetch_add(1, Ordering::Relaxed)),
¦ ·········ponto: Ponto::RiscoComando,
¦ ·········estado,
¦ ·········opcoes,
¦ ·····}
¦ }¦
¦ static CONTADOR_RISCO: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
¦ use std::sync::atomic::Ordering;
¦ >>>TROCAR

— claude-sonnet-5-5 via GhostCLI · entrada 23739 / saída 5381 tokens