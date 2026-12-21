¦ === BUSCAR/TROCAR crates/zylos-risco-comando/src/lib.rs ===
¦ use std::path::PathBuf;
===
¦ use std::path::PathBuf;
¦ use std::sync::atomic::{AtomicU64, Ordering};
===
¦ /// Commands that destroy data as their primary purpose.
===
¦ /// Commands that destroy data as their primary purpose.
===
¦ /// Assess a single shellcommand string.
¦ ///
¦ /// This is the crate's entry point and is intentionally total: any input,
¦ /// including garbage, produces an assessment rather than an error.
¦ pub fn avaliar(command: &str, ctx: &ContextoRisco) -> Avaliacao {
===
¦ /// Assess a single shell command string.
¦ ///
¦ /// This is the crate's entry point and is intentionally total: any input,
¦ /// including garbage, produces an assessment rather than an error.
¦ pub fn avaliar(command: &str, ctx: &ContextoRisco) -> Avaliacao {
¦ let avaliacao = avaliar_interno(command, ctx);
¦ if zylos_decisor::sombra::ativa() {
¦ observar_sombra(command, &avaliacao);¦ }¦  avaliacao
¦ }
¦
¦ /// Avalia o comando sem tocar na sombra do decisor.
¦ fn avaliar_interno(command: &str, ctx: &ContextoRisco) -> Avaliacao {
===
¦ if achados.is_empty() {
¦   return Avaliacao::segura();¦ }
¦  Avaliacao::from_findings(achados)
¦ }
===
¦ if achados.is_empty() {
¦ return Avaliacao::segura();
¦ }
¦ Avaliacao::from_findings(achados)
¦ }
¦
¦ /// Contador de casos de sombra para o ponto de risco de comando.
¦ static CONTADOR_SOMBRA: AtomicU64 = AtomicU64::new(0);¦
¦ /// Monta o caso de sombra para a avaliação de risco de um comando.
¦ ///
¦ /// As opções são os raios de explosão em `snake_case`; a escolha da regra é
¦ /// o raio devolvido. O estado resume os sinais usados pela regra (rótulos
¦ /// e regras dos achados, primeiro programa e número de partes), sem o
¦ /// comando inteiro.
¦ fn caso_para_sombra(command: &str, avaliacao: &Avaliacao) -> zylos_decisor::Caso {
¦ let n = CONTADOR_SOMBRA.fetch_add(1, Ordering::Relaxed) + 1;
¦ let mut estado = String::new();
¦ for achado in &avaliacao.achados {
¦  estado.push_str(&format!(
¦  "{}: {}\n",
¦ achado.nivel.nome(),
¦  achado.motivo¦ ));
¦ }
¦ let programa = command.split_whitespace().next().unwrap_or("");
¦ let partes = command.split_whitespace().count();
¦ estado.push_str(&format!(
¦  "programa: {programa}\npartes: {partes}"
¦ ));
¦ let estado: String = estado.chars().take(2000).collect();
¦ zylos_decisor::Caso {
¦  id: format!("risco_comando-{n}"),
¦ ponto: zylos_decisor::Ponto::RiscoComando,
¦ estado,
¦ opcoes: vec![
¦  zylos_decisor::Opcao {
¦  id: "seguro".to_string(),
¦   descricao: "Comando seguro, sem risco de destruição.".to_string(),
¦ },
¦ zylos_decisor::Opcao {
¦  id: "baixo".to_string(),
¦  descricao: "Risco baixo, contido na pasta de trabalho.".to_string(),
¦ },
¦ zylos_decisor::Opcao {
¦  id: "confirmar".to_string(),
¦  descricao: "Risco incerto, pede confirmação antes de rodar.".to_string(),
¦ },
¦ zylos_decisor::Opcao {
¦  id: "catastrofico".to_string(),
¦   descricao: "Risco catastrófico, nunca roda sem proteção.".to_string(),
¦   },
¦   ],
¦ }
¦ }
¦
¦ /// Observa a avaliação de risco em modo sombra, sem mudar a decisão.
¦ fn observar_sombra(command: &str, avaliacao: &Avaliacao) {
¦ let caso = caso_para_sombra(command, avaliacao);
¦ zylos_decisor::sombra::observar(caso, avaliacao.nivel.nome());
¦ }
===
¦ #[cfg(test)]
¦ #[path = "assess_tests.rs"]
¦ mod assess_tests;
===¦ #[cfg(test)]
¦ #[path = "assess_tests.rs"]
¦ mod assess_tests;
¦
¦ #[cfg(test)]
¦ mod sombra_tests {¦  use super::*;
¦
¦ /// O caso de sombra é válido e a escolha da regra está entre as opções.
¦ #[test]
¦ fn caso_para_sombra_valido() {
¦  let ctx = ContextoRisco::default();
¦ let avaliacao = avaliar("rm -rf /tmp/lixo", &ctx);
¦ let caso = caso_para_sombra("rm -rf /tmp/lixo", &avaliacao);
¦   assert!(caso.validar().is_ok());
¦ assert!(caso.opcoes.iter().any(|o| o.id == avaliacao.nivel.nome()));
¦ }
¦ }

— gpt-6-astra via GhostCLI · entrada 16737 / saída 1184 tokens