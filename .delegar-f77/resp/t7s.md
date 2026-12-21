¦ === BUSCAR/TROCAR crates/zylos-agente/src/trajetorias.rs ===
¦ use crate::{EstadoExecucao, Execucao, TipoPasso};
¦ 
¦ /// Por que uma execução ficou de fora.
=== 
¦ use crate::{EstadoExecucao, Execucao, TipoPasso};
¦ 
¦ /// Por que uma execução ficou de fora.
¦ #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
¦#[serde(rename_all = "snake_case")]
¦ pub enum Descarte {
¦ NaoConcluida,
¦ Pendente,
¦ ErroDeFerramenta,
¦ Compactada,
¦  DadoSensivel,
¦ }
¦ 
¦ /// Motivo de um exemplo de decisor descartado.
¦ #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
¦ #[serde(rename_all = "snake_case")]
¦ pub enum DescarteDecisor {
¦ /// A opção certa não está entre as opções do caso.
¦   AlvoInvalido,¦ }
¦ 
¦ /// Exporta os exemplos do decisor (na ordem dada).
¦ ///¦ /// Cada exemplo vira uma linha JSON com `id`, `ponto` (rótulo do ponto
¦ /// de decisão), `estado`, `opcoes` (id e descrição), `alvo` (a opção
¦ /// certa), `regra` (a escolha da regra), `sombra` (pares id/prob
¦ /// ou `null`) e `fonte`. A divisão treino/validação usa
¦ /// [`na_validacao`] sobre o id do caso com a semente dada; o
¦ /// manifesto lista primeiro o treino e depois a validação, cada
¦ /// entrada com `conjunto` e `caso` (`id` e `ponto`). Exemplos cujo
¦ /// alvo não está entre as opções vão para `descartadas`, com o
¦ /// motivo [`DescarteDecisor::AlvoInvalido`].
¦ pub fn exportar_decisor(
¦ exemplos: &[zylos_decisor::registro::Exemplo],
¦  fracao_validacao: f64,
¦ semente: &str,
¦ ) -> Exportacao {
¦ let mut x = Exportacao::default();
¦ let mut man_val = Vec::new();
¦ for exemplo in exemplos {
¦ let caso = &exemplo.caso;
¦ if !caso.opcoes.iter().any(|opcao| opcao.id == exemplo.opcao_certa) {
¦ x.descartadas.push(json!({
¦ "id": caso.id,
¦  "motivo": DescarteDecisor::AlvoInvalido,
¦ }));
¦ continue;
¦  }
¦ let sombra = exemplo.sombra.as_ref().map(|distribuicao| {
¦  Value::Array(
¦  distribuicao
¦  .pares()
¦  .iter()
¦    .map(|(id, prob)| Value::Array(vec![Value::String(id.clone()), json!(prob)]))¦  .collect(),
¦ )
¦ });
¦ let linha = json!({
¦ "id": caso.id,
¦  "ponto": caso.ponto.rotulo(),
¦ "estado": caso.estado,¦ "opcoes": caso.opcoes.iter().map(|opcao| json!({
¦ "id": opcao.id,
¦  "descricao": opcao.descricao,
¦   })).collect::<Vec<_>>(),
¦ "alvo": exemplo.opcao_certa,
¦  "regra": exemplo.escolha_da_regra,¦ "sombra": sombra,
¦ "fonte": exemplo.fonte,
¦ });
¦ let item = json!({"id": caso.id, "ponto": caso.ponto.rotulo()});
¦ if na_validacao(&caso.id, semente, fracao_validacao) {
¦   x.validacao.push(linha);
¦  man_val.push(json!({"conjunto": "validacao", "caso": item}));
¦ } else {
¦ x.treino.push(linha);
¦  x.manifesto
¦  .push(json!({"conjunto": "treino", "caso": item}));
¦ }
¦ }
¦ x.manifesto.extend(man_val);
¦  x
¦ }
¦ 
¦ fn texto(partes: &[Parte]) -> String {
>>>TROCAR
¦ === BUSCAR/TROCAR crates/zylos-agente/src/trajetorias.rs ===
¦ #[test]
¦ fn descarta_com_motivo_e_divide_de_forma_estavel() {
=== 
¦  fn exemplo_decisor(id: &str, opcao_certa: &str) -> zylos_decisor::registro::Exemplo {
¦ zylos_decisor::registro::Exemplo {
¦  caso: zylos_decisor::Caso {
¦   id: id.to_string(),
¦   ponto: zylos_decisor::Ponto::Roteador,
¦  estado: "estado".to_string(),
¦  opcoes: vec![
¦ zylos_decisor::Opcao {
¦   id: "a".to_string(),
¦    descricao: "opção a".to_string(),
¦ },
¦ zylos_decisor::Opcao {
¦  id: "b".to_string(),
¦   descricao: "opção b".to_string(),
¦ },
¦ ],
¦ },
¦  escolha_da_regra: "a".to_string(),
¦  sombra: None,
¦  opcao_certa: opcao_certa.to_string(),
¦  fonte: "regra".to_string(),
¦ }
¦ }
¦ ¦ #[test]
¦ fn exportar_decisor_separa_de_forma_estavel() {
¦  let exemplos: Vec<_> = (0..200)
¦ .map(|i| exemplo_decisor(&format!("d{i}"), "a"))
¦  .collect();
¦ let x = exportar_decisor(&exemplos, 0.1, "semente");
¦ let y = exportar_decisor(&exemplos, 0.1, "semente");¦  assert_eq!(x, y);
¦ assert_eq!(x.treino.len() + x.validacao.len(), 200);
¦ assert!(x.descartadas.is_empty());
¦ assert!(
¦ (10..=35).contains(&x.validacao.len()),
¦ "{}",
¦   x.validacao.len()
¦ );
¦ assert_eq!(x.manifesto.len(), 200);
¦ assert_eq!(x.manifesto[x.treino.len()]["conjunto"], "validacao");
¦  assert_eq!(x.treino[0]["ponto"], "roteador");
¦  assert_eq!(x.treino[0]["alvo"], "a");
¦  assert_eq!(x.treino[0]["regra"], "a");
¦   assert_eq!(x.treino[0]["fonte"], "regra");¦ assert!(x.treino[0]["sombra"].is_null());
¦   assert_eq!(x.treino[0]["opcoes"][0]["id"], "a");
¦  assert_eq!(x.treino[0]["opcoes"][0]["descricao"], "opção a");
¦ // Fração 0: tudo treino.
¦ let z = exportar_decisor(&exemplos, 0.0, "semente");
¦  assert!(z.validacao.is_empty());
¦  assert_eq!(z.treino.len(), 200);
¦ }
¦ ¦ #[test]
¦ fn exportar_decisor_descarta_alvo_invalido() {
¦ let exemplos = vec![
¦  exemplo_decisor("ok", "a"),
¦   exemplo_decisor("ruim", "inexistente"),
¦ ];
¦ let x = exportar_decisor(&exemplos, 0.0, "semente");
¦  assert_eq!(x.treino.len(), 1);
¦   assert_eq!(x.treino[0]["id"], "ok");
¦  assert_eq!(x.descartadas.len(), 1);
¦  assert_eq!(x.descartadas[0]["id"], "ruim");
¦ assert_eq!(x.descartadas[0]["motivo"], "alvo_invalido");
¦ }
¦ ¦ #[test]
¦ fn descarta_com_motivo_e_divide_de_forma_estavel() {
>>>TROCAR

— claude-sonnet-5-5 via GhostCLI · entrada 10509 / saída 1825 tokens